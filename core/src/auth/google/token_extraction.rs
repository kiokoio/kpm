//! Exchanges the credentials file's refresh token for a Google OAuth access token.
use super::keys::CredentialsResult;
use reqwest::Client;
use serde::Deserialize;
use std::error::Error;
use std::{fmt, io};

/// Google's OAuth token endpoint.
pub static TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// What the token endpoint answers with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AccessToken {
    /// the bearer token to send as `Authorization: Bearer <token>`
    pub access_token: String,
    /// how long the token is valid for, in seconds from when it was issued
    pub expires_in: u64,
}

/// Why an access token could not be fetched.
#[derive(Debug)]
pub enum TokenError {
    /// the credentials file exists but could not be read or parsed
    ReadCredentials(io::Error),
    /// there is no credentials file to read
    NoCredentials,
    /// the request to the token endpoint failed or was refused
    Request(reqwest::Error),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenError::ReadCredentials(error) => {
                write!(f, "could not read the Google credentials file: {error}")
            }
            TokenError::NoCredentials => write!(
                f,
                "no Google credentials found, run `gcloud auth application-default login`"
            ),
            TokenError::Request(error) => {
                write!(f, "the Google token request failed: {error}")
            }
        }
    }
}

impl Error for TokenError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TokenError::ReadCredentials(error) => Some(error),
            TokenError::NoCredentials => None,
            TokenError::Request(error) => Some(error),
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

/// Exchanges a signed-in user's credentials for an access token.
///
/// # Arguments
/// * `fn_ptr` - a pointer to a function for reading the credentials
///
/// # Returns
/// The access token and its lifetime, or why it could not be fetched.
pub async fn fetch_access_token(
    fn_ptr: fn() -> CredentialsResult,
) -> Result<AccessToken, TokenError> {
    fetch_access_token_from(fn_ptr, &Client::new(), TOKEN_URL).await
}

/// `fetch_access_token` against a given endpoint, so a test can stand in for Google.
async fn fetch_access_token_from(
    fn_ptr: fn() -> CredentialsResult,
    client: &Client,
    url: &str,
) -> Result<AccessToken, TokenError> {
    let credentials = fn_ptr()?.ok_or(TokenError::NoCredentials)?;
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
    use super::super::keys::AuthorizedUserCredentials;
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};
    use tokio::runtime::Builder;

    fn credentials() -> CredentialsResult {
        Ok(Some(AuthorizedUserCredentials {
            credential_type: "authorized_user".to_string(),
            client_id: "id".to_string(),
            client_secret: "secret".to_string(),
            refresh_token: "refresh".to_string(),
            quota_project_id: None,
        }))
    }

    /// Serves one request with the given status line and JSON body, and hands back the URL to
    /// call and a handle yielding the request as it arrived.
    fn serve_once(status: &'static str, body: &'static str) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/token", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut received = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let read = stream.read(&mut chunk).unwrap();
                received.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&received);
                if let Some(head_end) = text.find("\r\n\r\n") {
                    let length = text
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    if received.len() >= head_end + 4 + length {
                        break;
                    }
                }
                if read == 0 {
                    break;
                }
            }
            let response = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8(received).unwrap()
        });
        (url, handle)
    }

    fn no_credentials() -> CredentialsResult {
        Ok(None)
    }

    fn unreadable_credentials() -> CredentialsResult {
        Err(io::Error::new(io::ErrorKind::InvalidData, "bad json"))
    }

    fn fetch_with(fn_ptr: fn() -> CredentialsResult, url: &str) -> Result<AccessToken, TokenError> {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(fetch_access_token_from(fn_ptr, &Client::new(), url))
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
                expires_in: 3599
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
        let error = fetch_with(no_credentials, "http://127.0.0.1:1/token").unwrap_err();

        assert!(matches!(error, TokenError::NoCredentials));
        assert!(
            error
                .to_string()
                .contains("gcloud auth application-default login")
        );
    }

    #[test]
    fn test_fetch_access_token_with_unreadable_credentials() {
        let error = fetch_with(unreadable_credentials, "http://127.0.0.1:1/token").unwrap_err();

        assert!(matches!(error, TokenError::ReadCredentials(_)));
    }
}
