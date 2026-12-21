//! Asks the metadata server of a machine on Google Cloud for an access token.
//!
//! A machine on Google Cloud (a virtual machine, a container on a cluster) runs as a service
//! account, and a server reachable only from the machine itself hands out tokens for it. There
//! is no credentials file and nothing to exchange.
use super::token_extraction::AccessToken;
use reqwest::Client;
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

/// Asks the metadata server for an access token.
///
/// Every failure means the same thing to the caller, that this source has no credentials to
/// give: the machine is not on Google Cloud, or it runs as no service account.
///
/// # Arguments
/// * `url` - the URL the metadata server gives a token at, [`METADATA_TOKEN_URL`] outside tests
///
/// # Returns
/// The access token and its lifetime, or `None` when the metadata server gave none.
pub async fn fetch_metadata_token(url: &str) -> Option<AccessToken> {
    let client = Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .ok()?;
    let (header, flavor) = METADATA_FLAVOR_HEADER;
    client
        .get(url)
        .header(header, flavor)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()
}

#[cfg(test)]
mod tests {
    use super::super::test_server::serve_once;
    use super::*;
    use tokio::runtime::Builder;

    fn fetch(url: &str) -> Option<AccessToken> {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(fetch_metadata_token(url))
    }

    #[test]
    fn test_fetch_metadata_token_sends_the_flavor_header() {
        let (url, server) = serve_once(
            "200 OK",
            r#"{"access_token":"abc","expires_in":3599,"token_type":"Bearer"}"#,
        );

        let token = fetch(&url).expect("should give a token");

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
        assert_eq!(fetch("http://127.0.0.1:1/token"), None);
    }

    #[test]
    fn test_fetch_metadata_token_without_a_service_account() {
        let (url, server) = serve_once("404 Not Found", "{}");

        assert_eq!(fetch(&url), None);
        server.join().unwrap();
    }

    #[test]
    fn test_fetch_metadata_token_with_an_answer_that_is_no_token() {
        let (url, server) = serve_once("200 OK", r#"{"hello":"world"}"#);

        assert_eq!(fetch(&url), None);
        server.join().unwrap();
    }
}
