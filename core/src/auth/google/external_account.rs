//! Follows the credentials file of a workload identity federation to an access token.
//!
//! A workload outside Google Cloud, a CI job for one, has a token of its own that says who it
//! is. Its credentials file says where to get that token and where to exchange it. Every URL
//! and name used here comes from the file, in up to three requests:
//!
//! 1. the workload's own token is fetched from the file's credential source
//! 2. that token is exchanged for a Google access token at the file's token endpoint
//! 3. when the file names a service account, the exchanged token is turned into that account's
use super::keys::{CredentialSource, ExternalAccountCredentials};
use super::token_extraction::{AccessToken, TokenError};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

/// The scope asked for: access to Google Cloud as far as the identity's own roles allow.
static CLOUD_PLATFORM_SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";

/// The grant type of a token exchange.
static TOKEN_EXCHANGE_GRANT: &str = "urn:ietf:params:oauth:grant-type:token-exchange";

/// The kind of token asked for in the exchange.
static ACCESS_TOKEN_TYPE: &str = "urn:ietf:params:oauth:token-type:access_token";

/// How long a service account's token is asked to last, in seconds. One hour is the longest
/// that is granted everywhere.
static SERVICE_ACCOUNT_TOKEN_LIFETIME: u64 = 3600;

/// What the service account endpoint answers with.
#[derive(Debug, Deserialize)]
struct ServiceAccountToken {
    /// the service account's access token
    #[serde(rename = "accessToken")]
    access_token: String,
}

/// Follows a workload's credentials to an access token.
///
/// # Arguments
/// * `credentials` - the workload's credentials file
/// * `client` - the client the requests are made with
///
/// # Returns
/// The access token and its lifetime, or why it could not be fetched.
pub async fn exchange_external_account(
    credentials: &ExternalAccountCredentials,
    client: &Client,
) -> Result<AccessToken, TokenError> {
    let subject_token = fetch_subject_token(&credentials.credential_source, client).await?;
    let exchanged = exchange_subject_token(credentials, &subject_token, client).await?;
    match &credentials.service_account_impersonation_url {
        Some(url) => fetch_service_account_token(url, &exchanged.access_token, client).await,
        None => Ok(exchanged),
    }
}

/// Fetches the workload's own token from its credential source.
///
/// # Arguments
/// * `source` - where the token comes from
/// * `client` - the client the request is made with
///
/// # Returns
/// The token, or an error when the request failed or its answer does not hold the token.
async fn fetch_subject_token(
    source: &CredentialSource,
    client: &Client,
) -> Result<String, TokenError> {
    let url = source.url.as_deref().ok_or_else(|| {
        TokenError::SubjectToken("the credentials file names no URL to get it from".to_string())
    })?;
    let mut request = client.get(url);
    for (name, value) in &source.headers {
        request = request.header(name, value);
    }
    let body = request.send().await?.error_for_status()?.text().await?;
    read_subject_token(source, &body)
}

/// Reads the workload's token out of the answer of its credential source.
///
/// # Arguments
/// * `source` - where the token came from, which says how the answer holds it
/// * `body` - the body of the answer
fn read_subject_token(source: &CredentialSource, body: &str) -> Result<String, TokenError> {
    let format_type = source
        .format
        .as_ref()
        .map_or("text", |format| format.format_type.as_str());
    let token = match format_type {
        "text" => body.trim().to_string(),
        "json" => {
            let field = source
                .format
                .as_ref()
                .and_then(|format| format.subject_token_field_name.as_deref())
                .ok_or_else(|| {
                    TokenError::SubjectToken(
                        "the credentials file does not name the field that holds it".to_string(),
                    )
                })?;
            let value: serde_json::Value = serde_json::from_str(body).map_err(|error| {
                TokenError::SubjectToken(format!("the answer is not JSON: {error}"))
            })?;
            value
                .get(field)
                .and_then(|found| found.as_str())
                .ok_or_else(|| {
                    TokenError::SubjectToken(format!("the answer has no text field `{field}`"))
                })?
                .to_string()
        }
        other => {
            return Err(TokenError::SubjectToken(format!(
                "the format `{other}` is not supported"
            )));
        }
    };
    if token.is_empty() {
        return Err(TokenError::SubjectToken("the answer is empty".to_string()));
    }
    Ok(token)
}

/// Exchanges the workload's own token for a Google access token.
///
/// # Arguments
/// * `credentials` - the workload's credentials file
/// * `subject_token` - the workload's own token
/// * `client` - the client the request is made with
async fn exchange_subject_token(
    credentials: &ExternalAccountCredentials,
    subject_token: &str,
    client: &Client,
) -> Result<AccessToken, TokenError> {
    let token = client
        .post(&credentials.token_url)
        .json(&json!({
            "grantType": TOKEN_EXCHANGE_GRANT,
            "audience": credentials.audience,
            "scope": CLOUD_PLATFORM_SCOPE,
            "requestedTokenType": ACCESS_TOKEN_TYPE,
            "subjectToken": subject_token,
            "subjectTokenType": credentials.subject_token_type,
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(token)
}

/// Turns an exchanged token into an access token of the service account the workload acts as.
///
/// # Arguments
/// * `url` - the endpoint of the service account, from the credentials file
/// * `exchanged_token` - the access token the exchange gave
/// * `client` - the client the request is made with
async fn fetch_service_account_token(
    url: &str,
    exchanged_token: &str,
    client: &Client,
) -> Result<AccessToken, TokenError> {
    let token: ServiceAccountToken = client
        .post(url)
        .bearer_auth(exchanged_token)
        .json(&json!({
            "scope": [CLOUD_PLATFORM_SCOPE],
            "lifetime": format!("{SERVICE_ACCOUNT_TOKEN_LIFETIME}s"),
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(AccessToken {
        access_token: token.access_token,
        expires_in: Some(SERVICE_ACCOUNT_TOKEN_LIFETIME),
    })
}

#[cfg(test)]
mod tests {
    use super::super::keys::CredentialSourceFormat;
    use super::super::test_server::serve_once;
    use super::*;
    use std::collections::HashMap;
    use tokio::runtime::Builder;

    fn json_source(url: &str) -> CredentialSource {
        CredentialSource {
            url: Some(url.to_string()),
            headers: HashMap::from([(
                "Authorization".to_string(),
                "Bearer request-token".to_string(),
            )]),
            format: Some(CredentialSourceFormat {
                format_type: "json".to_string(),
                subject_token_field_name: Some("value".to_string()),
            }),
        }
    }

    fn credentials(
        source_url: &str,
        token_url: &str,
        service_account_url: Option<&str>,
    ) -> ExternalAccountCredentials {
        ExternalAccountCredentials {
            audience: "//iam.googleapis.com/my-provider".to_string(),
            subject_token_type: "urn:ietf:params:oauth:token-type:jwt".to_string(),
            token_url: token_url.to_string(),
            service_account_impersonation_url: service_account_url.map(str::to_string),
            credential_source: json_source(source_url),
        }
    }

    fn exchange(credentials: &ExternalAccountCredentials) -> Result<AccessToken, TokenError> {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(exchange_external_account(credentials, &Client::new()))
    }

    /// The JSON body of a request as a test server received it.
    fn body_of(request: &str) -> serde_json::Value {
        let body = request
            .split("\r\n\r\n")
            .nth(1)
            .expect("should have a body");
        serde_json::from_str(body).expect("the body should be JSON")
    }

    #[test]
    fn test_exchange_as_a_service_account() {
        let (source_url, source) = serve_once("200 OK", r#"{"value":"workload-token"}"#);
        let (token_url, sts) = serve_once(
            "200 OK",
            r#"{"access_token":"exchanged","issued_token_type":"urn:ietf:params:oauth:token-type:access_token","token_type":"Bearer","expires_in":3600}"#,
        );
        let (account_url, account) = serve_once(
            "200 OK",
            r#"{"accessToken":"account-token","expireTime":"2030-01-01T00:00:00Z"}"#,
        );

        let token = exchange(&credentials(&source_url, &token_url, Some(&account_url))).unwrap();

        assert_eq!(
            token,
            AccessToken {
                access_token: "account-token".to_string(),
                expires_in: Some(3600)
            }
        );

        let request = source.join().unwrap();
        assert!(request.starts_with("GET /token "));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer request-token")
        );

        let request = sts.join().unwrap();
        assert!(request.starts_with("POST /token "));
        // the exchange is told who is asking by the token in its body alone
        assert!(!request.to_ascii_lowercase().contains("authorization:"));
        assert_eq!(
            body_of(&request),
            json!({
                "grantType": "urn:ietf:params:oauth:grant-type:token-exchange",
                "audience": "//iam.googleapis.com/my-provider",
                "scope": "https://www.googleapis.com/auth/cloud-platform",
                "requestedTokenType": "urn:ietf:params:oauth:token-type:access_token",
                "subjectToken": "workload-token",
                "subjectTokenType": "urn:ietf:params:oauth:token-type:jwt",
            })
        );

        let request = account.join().unwrap();
        assert!(request.starts_with("POST /token "));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer exchanged")
        );
        assert_eq!(
            body_of(&request),
            json!({
                "scope": ["https://www.googleapis.com/auth/cloud-platform"],
                "lifetime": "3600s",
            })
        );
    }

    #[test]
    fn test_exchange_without_a_service_account() {
        let (source_url, source) = serve_once("200 OK", r#"{"value":"workload-token"}"#);
        let (token_url, sts) = serve_once(
            "200 OK",
            r#"{"access_token":"exchanged","token_type":"Bearer","expires_in":3600}"#,
        );

        let token = exchange(&credentials(&source_url, &token_url, None)).unwrap();

        assert_eq!(
            token,
            AccessToken {
                access_token: "exchanged".to_string(),
                expires_in: Some(3600)
            }
        );
        source.join().unwrap();
        sts.join().unwrap();
    }

    #[test]
    fn test_exchange_refused() {
        let (source_url, source) = serve_once("200 OK", r#"{"value":"workload-token"}"#);
        let (token_url, sts) = serve_once("403 Forbidden", r#"{"error":"unauthorized_client"}"#);

        let error = exchange(&credentials(&source_url, &token_url, None)).unwrap_err();

        match error {
            TokenError::Request(error) => {
                assert_eq!(error.status(), Some(reqwest::StatusCode::FORBIDDEN))
            }
            other => panic!("expected a request error, got {other:?}"),
        }
        source.join().unwrap();
        sts.join().unwrap();
    }

    #[test]
    fn test_read_subject_token_from_json() {
        let token = read_subject_token(&json_source("unused"), r#"{"value":"abc"}"#).unwrap();

        assert_eq!(token, "abc");
    }

    #[test]
    fn test_read_subject_token_from_text() {
        let mut source = json_source("unused");
        source.format = None;

        let token = read_subject_token(&source, "abc\n").unwrap();

        assert_eq!(token, "abc");
    }

    #[test]
    fn test_read_subject_token_errors() {
        let source = json_source("unused");
        let mut unnamed = json_source("unused");
        unnamed.format = Some(CredentialSourceFormat {
            format_type: "json".to_string(),
            subject_token_field_name: None,
        });
        let mut unknown = json_source("unused");
        unknown.format = Some(CredentialSourceFormat {
            format_type: "xml".to_string(),
            subject_token_field_name: None,
        });
        let mut text = json_source("unused");
        text.format = None;

        for (source, body, expected) in [
            (&source, "not json", "is not JSON"),
            (&source, r#"{"other":"abc"}"#, "no text field `value`"),
            (&source, r#"{"value":""}"#, "is empty"),
            (&unnamed, r#"{"value":"abc"}"#, "does not name the field"),
            (&unknown, "<value>abc</value>", "`xml` is not supported"),
            (&text, "  ", "is empty"),
        ] {
            let error = read_subject_token(source, body).unwrap_err();
            assert!(
                error.to_string().contains(expected),
                "expected `{expected}` in `{error}`"
            );
        }
    }
}
