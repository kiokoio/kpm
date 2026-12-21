//! Asks the metadata server of a machine on Google Cloud for an access token.
//!
//! A machine on Google Cloud (a virtual machine, a container on a cluster) runs as a service
//! account, and a server reachable only from the machine itself hands out tokens for it. There
//! is no credentials file and nothing to exchange.
use super::token_extraction::{AccessToken, TokenError};
use reqwest::{Client, StatusCode};
use std::time::Duration;

/// Where the metadata server gives a token for the service account the machine runs as.
pub static METADATA_TOKEN_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token";

/// The header the metadata server asks for, to tell a deliberate request from a stray one.
static METADATA_FLAVOR_HEADER: (&str, &str) = ("Metadata-Flavor", "Google");

/// How long to wait for a connection. Off Google Cloud nothing answers, and that must not
/// hold up the error the user is about to get.
static CONNECT_TIMEOUT: Duration = Duration::from_secs(1);

/// How long to wait for the whole answer.
static REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// How many times the metadata server is asked while it answers that it is busy.
static ATTEMPTS: u32 = 3;

/// How long to wait before asking a busy metadata server again; doubled after each try.
static RETRY_DELAY: Duration = Duration::from_millis(250);

/// Asks the metadata server for an access token.
///
/// # Arguments
/// * `url` - the URL the metadata server gives a token at, [`METADATA_TOKEN_URL`] outside tests
///
/// # Returns
/// The access token and its lifetime; `None` when this source has no credentials to give,
/// because the machine is not on Google Cloud or runs as no service account; or an error when
/// the metadata server is there and kept answering that it is busy.
pub async fn fetch_metadata_token(url: &str) -> Result<Option<AccessToken>, TokenError> {
    fetch_metadata_token_with(url, RETRY_DELAY).await
}

/// `fetch_metadata_token` with the wait between tries passed in, so a test need not wait.
async fn fetch_metadata_token_with(
    url: &str,
    retry_delay: Duration,
) -> Result<Option<AccessToken>, TokenError> {
    // The metadata server is reached directly and never through a proxy: a proxy set in the
    // environment is for the outside world and cannot reach it.
    let Ok(client) = Client::builder()
        .no_proxy()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
    else {
        return Ok(None);
    };
    let (header, flavor) = METADATA_FLAVOR_HEADER;

    let mut delay = retry_delay;
    let mut attempt = 1;
    loop {
        // nothing answering means the machine is not on Google Cloud
        let Ok(response) = client.get(url).header(header, flavor).send().await else {
            return Ok(None);
        };
        let status = response.status();
        if is_busy(status) {
            if attempt == ATTEMPTS {
                return Err(TokenError::Metadata(format!(
                    "it answered {status} to each of {ATTEMPTS} tries"
                )));
            }
            tokio::time::sleep(delay).await;
            delay *= 2;
            attempt += 1;
            continue;
        }
        if !status.is_success() {
            // the machine runs as no service account, or what answered is no metadata server
            return Ok(None);
        }
        return Ok(response.json().await.ok());
    }
}

/// Whether a status says the metadata server is there but cannot answer right now: it limits
/// how often it is asked, and it can be briefly unavailable while a machine starts.
fn is_busy(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

#[cfg(test)]
mod tests {
    use super::super::test_server::{serve_once, serve_sequence};
    use super::*;
    use tokio::runtime::Builder;

    static TOKEN: &str = r#"{"access_token":"abc","expires_in":3599,"token_type":"Bearer"}"#;

    fn fetch(url: &str) -> Result<Option<AccessToken>, TokenError> {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(fetch_metadata_token_with(url, Duration::from_millis(1)))
    }

    #[test]
    fn test_fetch_metadata_token_sends_the_flavor_header() {
        let (url, server) = serve_once("200 OK", TOKEN);

        let token = fetch(&url).unwrap().expect("should give a token");

        assert_eq!(
            token,
            AccessToken {
                access_token: "abc".to_string(),
                expires_in: Some(3599)
            }
        );
        let request = server.join().unwrap();
        assert!(request.starts_with("GET /token "));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("metadata-flavor: google")
        );
    }

    #[test]
    fn test_fetch_metadata_token_off_google_cloud() {
        // nothing listens here, as off Google Cloud
        assert_eq!(fetch("http://127.0.0.1:1/token").unwrap(), None);
    }

    #[test]
    fn test_fetch_metadata_token_without_a_service_account() {
        let (url, server) = serve_once("404 Not Found", "{}");

        assert_eq!(fetch(&url).unwrap(), None);
        server.join().unwrap();
    }

    #[test]
    fn test_fetch_metadata_token_with_an_answer_that_is_no_token() {
        let (url, server) = serve_once("200 OK", r#"{"hello":"world"}"#);

        assert_eq!(fetch(&url).unwrap(), None);
        server.join().unwrap();
    }

    #[test]
    fn test_fetch_metadata_token_asks_again_when_the_server_is_busy() {
        let (url, server) = serve_sequence(vec![
            ("503 Service Unavailable", "{}"),
            ("429 Too Many Requests", "{}"),
            ("200 OK", TOKEN),
        ]);

        let token = fetch(&url).unwrap().expect("should give a token");

        assert_eq!(token.access_token, "abc");
        assert_eq!(server.join().unwrap().len(), 3);
    }

    #[test]
    fn test_fetch_metadata_token_gives_up_on_a_server_that_stays_busy() {
        let (url, server) = serve_sequence(vec![
            ("503 Service Unavailable", "{}"),
            ("503 Service Unavailable", "{}"),
            ("503 Service Unavailable", "{}"),
        ]);

        let error = fetch(&url).unwrap_err();

        assert!(matches!(error, TokenError::Metadata(_)));
        assert!(error.to_string().contains("503"));
        assert!(!error.to_string().contains("gcloud"));
        server.join().unwrap();
    }
}
