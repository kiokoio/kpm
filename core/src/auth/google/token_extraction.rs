//! Gets a Google OAuth access token from whichever source of credentials the machine has.
//!
//! The sources, in the order they are tried:
//!
//! 1. a token given in the environment variable `KPM_GOOGLE_ACCESS_TOKEN`, used as it is
//! 2. the credentials file of a signed-in user, whose refresh token is exchanged
//! 3. the credentials file of a workload identity federation, which is followed to a token
//! 4. the metadata server, when there is no credentials file and the machine is on Google Cloud
use super::external_account::exchange_external_account;
use super::keys::read_given_token;
use super::keys::{ACCESS_TOKEN_ENV, AuthorizedUserCredentials, Credentials, CredentialsResult};
use super::metadata::{METADATA_TOKEN_URL, fetch_metadata_token};
use reqwest::Client;
use serde::Deserialize;
use std::error::Error;
use std::{fmt, io};

/// Google's OAuth token endpoint.
pub static TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// An access token and how long it lasts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AccessToken {
    /// the bearer token to send as `Authorization: Bearer <token>`
    pub access_token: String,
    /// how long the token is valid for, in seconds from when it was issued; `None` when
    /// whoever issued it did not say, as for a token given in the environment
    #[serde(default)]
    pub expires_in: Option<u64>,
}

/// Why an access token could not be fetched.
#[derive(Debug)]
pub enum TokenError {
    /// the credentials file exists but could not be read or parsed, or is of a kind that
    /// is not supported
    ReadCredentials(io::Error),
    /// no source of credentials has anything to give
    NoCredentials,
    /// a request for a token failed or was refused
    Request(reqwest::Error),
    /// a workload's own token could not be read from the answer of its credential source
    SubjectToken(String),
    /// the metadata server is there but did not give a token
    Metadata(String),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenError::ReadCredentials(error) => {
                write!(f, "could not read the Google credentials file: {error}")
            }
            TokenError::NoCredentials => write!(
                f,
                "no Google credentials found, run `gcloud auth application-default login` or set {ACCESS_TOKEN_ENV}"
            ),
            TokenError::Request(error) => {
                write!(f, "the Google token request failed: {error}")
            }
            TokenError::SubjectToken(message) => {
                write!(f, "could not get the workload's own token: {message}")
            }
            TokenError::Metadata(message) => write!(
                f,
                "the metadata server did not give a token: {message}; try again in a moment"
            ),
        }
    }
}

impl Error for TokenError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TokenError::ReadCredentials(error) => Some(error),
            TokenError::NoCredentials => None,
            TokenError::Request(error) => Some(error),
            TokenError::SubjectToken(_) => None,
            TokenError::Metadata(_) => None,
        }
    }
}

impl From<io::Error> for TokenError {
    fn from(error: io::Error) -> Self {
        TokenError::ReadCredentials(error)
    }
}

impl From<reqwest::Error> for TokenError {
    fn from(error: reqwest::Error) -> Self {
        TokenError::Request(error)
    }
}

/// Gets an access token from the first source of credentials that has one.
///
/// # Arguments
/// * `fn_ptr` - a pointer to a function for reading the credentials file
///
/// # Returns
/// The access token and its lifetime, or why it could not be fetched.
pub async fn fetch_access_token(
    fn_ptr: fn() -> CredentialsResult,
) -> Result<AccessToken, TokenError> {
    fetch_access_token_from(
        read_given_token(),
        fn_ptr,
        &Client::new(),
        TOKEN_URL,
        METADATA_TOKEN_URL,
    )
    .await
}

/// `fetch_access_token` with the given token and the endpoints passed in, so a test can stand
/// in for the environment and for Google.
///
/// # Arguments
/// * `given_token` - the token given in the environment, if any
/// * `fn_ptr` - a pointer to a function for reading the credentials file
/// * `client` - the client the requests are made with
/// * `token_url` - the endpoint a signed-in user's refresh token is exchanged at
/// * `metadata_url` - the URL the metadata server gives a token at
async fn fetch_access_token_from(
    given_token: Option<String>,
    fn_ptr: fn() -> CredentialsResult,
    client: &Client,
    token_url: &str,
    metadata_url: &str,
) -> Result<AccessToken, TokenError> {
    if let Some(access_token) = given_token {
        return Ok(AccessToken {
            access_token,
            expires_in: None,
        });
    }
    match fn_ptr()? {
        Some(Credentials::AuthorizedUser(credentials)) => {
            refresh_user_token(&credentials, client, token_url).await
        }
        Some(Credentials::ExternalAccount(credentials)) => {
            exchange_external_account(&credentials, client).await
        }
        // a machine with a credentials file never gets here, so the file always wins
        None => fetch_metadata_token(metadata_url)
            .await?
            .ok_or(TokenError::NoCredentials),
    }
}

/// Exchanges a signed-in user's refresh token for an access token.
///
/// # Arguments
/// * `credentials` - the signed-in user's credentials
/// * `client` - the client the request is made with
/// * `url` - the token endpoint
async fn refresh_user_token(
    credentials: &AuthorizedUserCredentials,
    client: &Client,
    url: &str,
) -> Result<AccessToken, TokenError> {
    let token = client
        .post(url)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", credentials.client_id.as_str()),
            ("client_secret", credentials.client_secret.as_str()),
            ("refresh_token", credentials.refresh_token.as_str()),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(token)
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::super::keys::{CredentialSource, ExternalAccountCredentials};
    use super::super::test_server::serve_once;
    use super::*;
    use std::collections::HashMap;
    use tokio::runtime::Builder;

    /// A URL nothing listens on, for a source that must not be asked or must find nothing.
    static NOWHERE: &str = "http://127.0.0.1:1/token";

    fn credentials() -> CredentialsResult {
        Ok(Some(Credentials::AuthorizedUser(
            AuthorizedUserCredentials {
                credential_type: "authorized_user".to_string(),
                client_id: "id".to_string(),
                client_secret: "secret".to_string(),
                refresh_token: "refresh".to_string(),
                quota_project_id: None,
            },
        )))
    }

    fn no_credentials() -> CredentialsResult {
        Ok(None)
    }

    fn unreadable_credentials() -> CredentialsResult {
        Err(io::Error::new(io::ErrorKind::InvalidData, "bad json"))
    }

    /// The credentials of a workload whose source is a URL nothing listens on.
    fn unreachable_external_account() -> CredentialsResult {
        Ok(Some(Credentials::ExternalAccount(
            ExternalAccountCredentials {
                audience: "audience".to_string(),
                subject_token_type: "urn:ietf:params:oauth:token-type:jwt".to_string(),
                token_url: NOWHERE.to_string(),
                service_account_impersonation_url: None,
                credential_source: CredentialSource {
                    url: Some(NOWHERE.to_string()),
                    headers: HashMap::new(),
                    format: None,
                },
            },
        )))
    }

    fn fetch_from(
        given_token: Option<&str>,
        fn_ptr: fn() -> CredentialsResult,
        url: &str,
        metadata_url: &str,
    ) -> Result<AccessToken, TokenError> {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(fetch_access_token_from(
            given_token.map(str::to_string),
            fn_ptr,
            &Client::new(),
            url,
            metadata_url,
        ))
    }

    fn fetch_with(fn_ptr: fn() -> CredentialsResult, url: &str) -> Result<AccessToken, TokenError> {
        fetch_from(None, fn_ptr, url, NOWHERE)
    }

    fn fetch(url: &str) -> Result<AccessToken, TokenError> {
        fetch_with(credentials, url)
    }

    #[test]
    fn test_fetch_access_token_sends_the_refresh_form() {
        let (url, server) = serve_once(
            "200 OK",
            r#"{"access_token":"abc","expires_in":3599,"token_type":"Bearer"}"#,
        );

        let token = fetch(&url).unwrap();

        assert_eq!(
            token,
            AccessToken {
                access_token: "abc".to_string(),
                expires_in: Some(3599)
            }
        );
        let request = server.join().unwrap();
        assert!(request.starts_with("POST /token "));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("content-type: application/x-www-form-urlencoded")
        );
        assert!(request.ends_with(
            "grant_type=refresh_token&client_id=id&client_secret=secret&refresh_token=refresh"
        ));
    }

    #[test]
    fn test_fetch_access_token_refused() {
        let (url, server) = serve_once("400 Bad Request", r#"{"error":"invalid_grant"}"#);

        let error = fetch(&url).unwrap_err();

        match error {
            TokenError::Request(error) => {
                assert_eq!(error.status(), Some(reqwest::StatusCode::BAD_REQUEST))
            }
            other => panic!("expected a request error, got {other:?}"),
        }
        server.join().unwrap();
    }

    #[test]
    fn test_fetch_access_token_without_credentials() {
        let error = fetch_with(no_credentials, NOWHERE).unwrap_err();

        assert!(matches!(error, TokenError::NoCredentials));
        assert!(
            error
                .to_string()
                .contains("gcloud auth application-default login")
        );
    }

    #[test]
    fn test_fetch_access_token_with_unreadable_credentials() {
        let error = fetch_with(unreadable_credentials, NOWHERE).unwrap_err();

        assert!(matches!(error, TokenError::ReadCredentials(_)));
    }

    #[test]
    fn test_no_credentials_names_the_variable() {
        let error = fetch_with(no_credentials, NOWHERE).unwrap_err();

        assert!(error.to_string().contains("KPM_GOOGLE_ACCESS_TOKEN"));
    }

    #[test]
    fn test_a_given_token_is_used_as_it_is() {
        // the credentials are unreadable and nothing listens, so any other source would fail
        let token = fetch_from(Some("given"), unreadable_credentials, NOWHERE, NOWHERE).unwrap();

        assert_eq!(
            token,
            AccessToken {
                access_token: "given".to_string(),
                expires_in: None
            }
        );
    }

    #[test]
    fn test_an_external_account_is_exchanged_not_refreshed() {
        let error = fetch_with(unreachable_external_account, NOWHERE).unwrap_err();

        // the request to the workload's credential source is the one that fails
        assert!(matches!(error, TokenError::Request(_)));
    }

    #[test]
    fn test_the_metadata_server_is_asked_without_a_credentials_file() {
        let (metadata_url, server) = serve_once(
            "200 OK",
            r#"{"access_token":"from-metadata","expires_in":3599,"token_type":"Bearer"}"#,
        );

        let token = fetch_from(None, no_credentials, NOWHERE, &metadata_url).unwrap();

        assert_eq!(token.access_token, "from-metadata");
        server.join().unwrap();
    }

    #[test]
    fn test_the_metadata_server_is_not_asked_with_a_credentials_file() {
        let (url, server) = serve_once(
            "200 OK",
            r#"{"access_token":"from-refresh","expires_in":3599,"token_type":"Bearer"}"#,
        );

        // nothing listens at the metadata URL, so asking it could only lose the token
        let token = fetch_from(None, credentials, &url, NOWHERE).unwrap();

        assert_eq!(token.access_token, "from-refresh");
        server.join().unwrap();
    }
}
