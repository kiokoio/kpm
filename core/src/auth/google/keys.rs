//! Where Google's application default credentials file lives on each operating system, and
//! the kinds of file kpm can read there.
//!
//! The file is written once by `gcloud auth application-default login`, or by whatever signs a
//! workload in (a CI job's login step, for one). Its location is a directory taken from an
//! environment variable plus a fixed path under it, so the full path is
//! `$CREDENTIALS_BASE_ENV/CREDENTIALS_RELATIVE_PATH`.

use reqwest::Url;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Error, ErrorKind};
use std::path::Path;
use std::{env, fs::read_to_string, path::PathBuf};
/// Environment variable that, when set, holds the full path of the credentials file and wins
/// over the default location.
pub static CREDENTIALS_PATH_ENV: &str = "GOOGLE_APPLICATION_CREDENTIALS";

/// Environment variable holding the directory the default location is under (macOS and Linux).
#[cfg(not(windows))]
pub static CREDENTIALS_BASE_ENV: &str = "HOME";

/// The credentials file, relative to `CREDENTIALS_BASE_ENV` (macOS and Linux).
#[cfg(not(windows))]
pub static CREDENTIALS_RELATIVE_PATH: &str = ".config/gcloud/application_default_credentials.json";

/// Environment variable holding the directory the default location is under (Windows).
#[cfg(windows)]
pub static CREDENTIALS_BASE_ENV: &str = "APPDATA";

/// The credentials file, relative to `CREDENTIALS_BASE_ENV` (Windows).
#[cfg(windows)]
pub static CREDENTIALS_RELATIVE_PATH: &str = "gcloud\\application_default_credentials.json";

/// The `type` a credentials file written by `gcloud auth application-default login` carries.
pub static AUTHORIZED_USER_TYPE: &str = "authorized_user";

/// The `type` a credentials file for workload identity federation carries.
pub static EXTERNAL_ACCOUNT_TYPE: &str = "external_account";

/// The domain of Google's APIs. A credentials file may only have tokens sent to hosts on it.
pub static GOOGLE_APIS_DOMAIN: &str = "googleapis.com";

/// The Google service that exchanges a workload's token, as the first label of its host.
static TOKEN_EXCHANGE_SERVICE: &str = "sts";

/// The Google service that gives a service account's token, as the first label of its host.
static SERVICE_ACCOUNT_SERVICE: &str = "iamcredentials";

/// Environment variable that, when set and not empty, holds an access token to use as it is.
/// It wins over every other source of credentials.
pub static ACCESS_TOKEN_ENV: &str = "KPM_GOOGLE_ACCESS_TOKEN";

pub type CredentialsResult = Result<Option<Credentials>, std::io::Error>;

/// A credentials file, by the kind of credentials it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credentials {
    /// a signed-in user, as written by `gcloud auth application-default login`
    AuthorizedUser(AuthorizedUserCredentials),
    /// a workload outside Google Cloud that exchanges a token of its own for a Google one
    ExternalAccount(ExternalAccountCredentials),
}

/// The application default credentials file of a signed-in user.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AuthorizedUserCredentials {
    /// the file's `type`, `AUTHORIZED_USER_TYPE` for this layout
    #[serde(rename = "type")]
    pub credential_type: String,
    /// the OAuth client the refresh token was issued to
    pub client_id: String,
    /// that client's secret
    pub client_secret: String,
    /// the long-lived token exchanged for access tokens
    pub refresh_token: String,
    /// the project billed for quota, when one was set
    #[serde(default)]
    pub quota_project_id: Option<String>,
}

/// The credentials file of a workload identity federation: it holds no token, only where the
/// workload gets its own token and where that token is exchanged for a Google one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExternalAccountCredentials {
    /// the workload identity provider the exchange is made for
    pub audience: String,
    /// the kind of token the workload presents, as a token type URN
    pub subject_token_type: String,
    /// the endpoint that exchanges the workload's token for a Google access token
    pub token_url: String,
    /// the endpoint that turns the exchanged token into a service account's, when the workload
    /// acts as a service account
    #[serde(default)]
    pub service_account_impersonation_url: Option<String>,
    /// where the workload's own token comes from
    pub credential_source: CredentialSource,
}

/// Where a workload's own token comes from. Only a URL is supported.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CredentialSource {
    /// the URL that answers with the token; `None` for the kinds of source kpm does not support
    #[serde(default)]
    pub url: Option<String>,
    /// the headers to send to `url`
    #[serde(default)]
    pub headers: HashMap<String, String>,
    /// how the answer of `url` holds the token; `None` means the body is the token
    #[serde(default)]
    pub format: Option<CredentialSourceFormat>,
}

/// How the answer of a credential source holds the token.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CredentialSourceFormat {
    /// `json` when the token is a field of a JSON body, `text` when the body is the token
    #[serde(rename = "type")]
    pub format_type: String,
    /// the name of the field holding the token, for the `json` format
    #[serde(default)]
    pub subject_token_field_name: Option<String>,
}

/// Reads the access token given in `ACCESS_TOKEN_ENV`.
///
/// # Returns
/// The token, or `None` when the variable is not set or holds nothing.
pub fn read_given_token() -> Option<String> {
    given_token_from(env::var(ACCESS_TOKEN_ENV).ok())
}

/// `read_given_token` for a given value of the variable.
fn given_token_from(value: Option<String>) -> Option<String> {
    let token = value?.trim().to_string();
    if token.is_empty() { None } else { Some(token) }
}

fn credentials_path() -> Option<PathBuf> {
    // get the full path from the environment
    if let Some(explcit) = env::var_os(CREDENTIALS_PATH_ENV) {
        return Some(PathBuf::from(explcit));
    }
    // get the credentials from the base environment variable
    let base = env::var_os(CREDENTIALS_BASE_ENV)?;
    Some(PathBuf::from(base).join(CREDENTIALS_RELATIVE_PATH))
}

/// Reads the credentials from the `.json` file.
///
/// # Returns
/// The credentials, `None` when there is no credentials file, or the error of a file that is
/// there but could not be read or parsed.
pub fn read_credentials() -> CredentialsResult {
    match credentials_path() {
        Some(path) => read_credentials_at(&path),
        None => Ok(None),
    }
}

/// `read_credentials` for a given path.
fn read_credentials_at(path: &Path) -> CredentialsResult {
    let raw_data = match read_to_string(path) {
        Ok(raw_data) => raw_data,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(Some(parse_credentials(&raw_data)?))
}

/// Parses the text of a credentials file into the kind its `type` names.
///
/// # Arguments
/// * `raw_data` - the JSON text of the file
///
/// # Returns
/// The credentials, or an error when the text is not JSON, lacks a field of its kind, or is of
/// a kind kpm cannot use.
fn parse_credentials(raw_data: &str) -> Result<Credentials, Error> {
    let value: serde_json::Value = serde_json::from_str(raw_data)?;
    let credential_type = value
        .get("type")
        .and_then(|found| found.as_str())
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "the file does not say its `type`"))?
        .to_string();

    if credential_type == AUTHORIZED_USER_TYPE {
        return Ok(Credentials::AuthorizedUser(serde_json::from_value(value)?));
    }
    if credential_type == EXTERNAL_ACCOUNT_TYPE {
        let credentials: ExternalAccountCredentials = serde_json::from_value(value)?;
        let Some(source_url) = &credentials.credential_source.url else {
            return Err(unsupported(
                "`external_account` credentials whose token does not come from a URL",
            ));
        };
        check_url("credential_source.url", source_url, None)?;
        check_url(
            "token_url",
            &credentials.token_url,
            Some(TOKEN_EXCHANGE_SERVICE),
        )?;
        if let Some(url) = &credentials.service_account_impersonation_url {
            check_url(
                "service_account_impersonation_url",
                url,
                Some(SERVICE_ACCOUNT_SERVICE),
            )?;
        }
        return Ok(Credentials::ExternalAccount(credentials));
    }
    Err(unsupported(&format!(
        "credentials of type `{credential_type}`"
    )))
}

/// Checks a URL a credentials file tells kpm to send a token to.
///
/// The file decides where the workload's own token and the token exchanged for it are sent,
/// so a file from somewhere untrusted could send them anywhere. Every URL has to be `https`,
/// and each of the two that receive a token has to be a host of the one Google service
/// meant to receive it.
///
/// # Arguments
/// * `field` - the name of the field in the file, for the error
/// * `url` - the URL the field holds
/// * `service` - the Google service the URL has to be a host of, or `None` for any host
fn check_url(field: &str, url: &str, service: Option<&str>) -> Result<(), Error> {
    let refuse = |why: &str| {
        Error::new(
            ErrorKind::InvalidData,
            format!("the file's `{field}` {why}"),
        )
    };
    let parsed = Url::parse(url).map_err(|_| refuse("is not a URL"))?;
    if parsed.scheme() != "https" {
        return Err(refuse("is not an https URL"));
    }
    if let Some(service) = service
        && !is_host_of_service(parsed.host_str().unwrap_or_default(), service)
    {
        return Err(refuse(&format!(
            "is not a host of {service}.{GOOGLE_APIS_DOMAIN}"
        )));
    }
    Ok(())
}

/// Whether a host is one a Google service answers at: the service's own name on
/// [`GOOGLE_APIS_DOMAIN`], or one of its regional or private forms. For the service `sts`:
///
/// - `sts.googleapis.com`
/// - `<region>.sts.googleapis.com` and `<region>-sts.googleapis.com`
/// - `sts.<region>.rep.googleapis.com`
/// - `sts-<name>.p.googleapis.com`
///
/// Being on the domain is not enough, and neither is the service's name somewhere in the
/// host: other services on the domain serve content that anyone can put there, under a name
/// of their choosing (`sts.storage.googleapis.com` is a storage bucket).
///
/// # Arguments
/// * `host` - the host of the URL
/// * `service` - the name of the service, as its first label
fn is_host_of_service(host: &str, service: &str) -> bool {
    let Some(labels) = host
        .strip_suffix(GOOGLE_APIS_DOMAIN)
        .and_then(|rest| rest.strip_suffix('.'))
    else {
        return false;
    };
    let labels: Vec<&str> = labels.split('.').collect();
    let named = |label: &str| !label.is_empty();
    match labels.as_slice() {
        [only] => {
            *only == service
                || only
                    .strip_suffix(service)
                    .and_then(|region| region.strip_suffix('-'))
                    .is_some_and(named)
        }
        [first, "p"] => first
            .strip_prefix(service)
            .and_then(|name| name.strip_prefix('-'))
            .is_some_and(named),
        [region, last] => *last == service && named(region),
        [first, region, "rep"] => *first == service && named(region),
        _ => false,
    }
}

/// The error of a credentials file that is sound but of a kind kpm cannot use.
fn unsupported(what: &str) -> Error {
    Error::new(
        ErrorKind::InvalidData,
        format!("{what} are not supported, set {ACCESS_TOKEN_ENV} to an access token instead"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{remove_file, write};
    use std::process;

    #[test]
    fn test_one() {
        let outcome = read_credentials;

        fn one(func: fn() -> CredentialsResult) {}
        one(outcome);
    }

    #[test]
    fn test_read_credentials_at_missing_file() {
        let path = env::temp_dir().join(format!("kpm-test-{}-no-credentials.json", process::id()));

        let outcome = read_credentials_at(&path).expect("a missing file is not an error");

        assert_eq!(outcome, None);
    }

    #[test]
    fn test_read_credentials_at_reads_the_file() {
        let path = env::temp_dir().join(format!("kpm-test-{}-credentials.json", process::id()));
        write(
            &path,
            r#"{"client_id":"id","client_secret":"secret","refresh_token":"refresh","type":"authorized_user"}"#,
        )
        .expect("should write the file");

        let outcome = read_credentials_at(&path).expect("should read the file");

        match outcome.expect("should be there") {
            Credentials::AuthorizedUser(credentials) => assert_eq!(credentials.client_id, "id"),
            other => panic!("expected a signed-in user, got {other:?}"),
        }
        remove_file(&path).expect("should clean up");
    }

    #[test]
    fn test_read_credentials_at_unparsable_file() {
        let path = env::temp_dir().join(format!("kpm-test-{}-bad-credentials.json", process::id()));
        write(&path, "not json").expect("should write the file");

        let outcome = read_credentials_at(&path);

        assert!(outcome.is_err());
        remove_file(&path).expect("should clean up");
    }

    #[test]
    fn test_authorized_user_credentials_parse() {
        let raw = r#"{
            "account": "",
            "client_id": "id.apps.googleusercontent.com",
            "client_secret": "secret",
            "quota_project_id": "my-project",
            "refresh_token": "refresh",
            "type": "authorized_user",
            "universe_domain": "googleapis.com"
        }"#;
        let parsed: AuthorizedUserCredentials = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.credential_type, AUTHORIZED_USER_TYPE);
        assert_eq!(parsed.client_id, "id.apps.googleusercontent.com");
        assert_eq!(parsed.client_secret, "secret");
        assert_eq!(parsed.refresh_token, "refresh");
        assert_eq!(parsed.quota_project_id.as_deref(), Some("my-project"));
    }

    #[test]
    fn test_authorized_user_credentials_without_quota_project() {
        let raw = r#"{
            "client_id": "id",
            "client_secret": "secret",
            "refresh_token": "refresh",
            "type": "authorized_user"
        }"#;
        let parsed: AuthorizedUserCredentials = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.quota_project_id, None);
    }

    #[test]
    fn test_given_token_from() {
        assert_eq!(given_token_from(None), None);
        assert_eq!(given_token_from(Some(String::new())), None);
        assert_eq!(given_token_from(Some("  \n".to_string())), None);
        assert_eq!(
            given_token_from(Some(" token\n".to_string())),
            Some("token".to_string())
        );
    }

    #[test]
    fn test_parse_credentials_of_an_external_account() {
        let raw = r#"{
            "type": "external_account",
            "audience": "//iam.googleapis.com/projects/1/locations/global/workloadIdentityPools/pool/providers/provider",
            "subject_token_type": "urn:ietf:params:oauth:token-type:jwt",
            "token_url": "https://sts.googleapis.com/v1/token",
            "service_account_impersonation_url": "https://iamcredentials.googleapis.com/v1/projects/-/serviceAccounts/reader@my-project.iam.gserviceaccount.com:generateAccessToken",
            "credential_source": {
                "url": "https://ci.example/token?audience=kpm",
                "headers": {"Authorization": "Bearer request-token"},
                "format": {"type": "json", "subject_token_field_name": "value"}
            },
            "universe_domain": "googleapis.com"
        }"#;

        let parsed = match parse_credentials(raw).expect("should parse") {
            Credentials::ExternalAccount(credentials) => credentials,
            other => panic!("expected an external account, got {other:?}"),
        };

        assert_eq!(parsed.token_url, "https://sts.googleapis.com/v1/token");
        assert!(parsed.service_account_impersonation_url.is_some());
        let source = parsed.credential_source;
        assert_eq!(
            source.url.as_deref(),
            Some("https://ci.example/token?audience=kpm")
        );
        assert_eq!(
            source.headers.get("Authorization").map(String::as_str),
            Some("Bearer request-token")
        );
        let format = source.format.expect("should have a format");
        assert_eq!(format.format_type, "json");
        assert_eq!(format.subject_token_field_name.as_deref(), Some("value"));
    }

    #[test]
    fn test_parse_credentials_of_an_external_account_without_a_url() {
        let raw = r#"{
            "type": "external_account",
            "audience": "audience",
            "subject_token_type": "urn:ietf:params:oauth:token-type:jwt",
            "token_url": "https://sts.googleapis.com/v1/token",
            "credential_source": {"file": "/var/run/token"}
        }"#;

        let error = parse_credentials(raw).unwrap_err();

        assert!(error.to_string().contains("are not supported"));
        assert!(error.to_string().contains(ACCESS_TOKEN_ENV));
    }

    #[test]
    fn test_parse_credentials_of_an_unsupported_type() {
        let raw = r#"{"type": "service_account", "client_email": "reader@my-project"}"#;

        let error = parse_credentials(raw).unwrap_err();

        assert_eq!(
            error.to_string(),
            "credentials of type `service_account` are not supported, set KPM_GOOGLE_ACCESS_TOKEN to an access token instead"
        );
    }

    #[test]
    fn test_parse_credentials_without_a_type() {
        let error = parse_credentials(r#"{"client_id": "id"}"#).unwrap_err();

        assert!(error.to_string().contains("does not say its `type`"));
    }

    /// An external account file with the given URLs, everything else sound.
    fn external_account_with(source_url: &str, token_url: &str, account_url: &str) -> String {
        format!(
            r#"{{
                "type": "external_account",
                "audience": "audience",
                "subject_token_type": "urn:ietf:params:oauth:token-type:jwt",
                "token_url": "{token_url}",
                "service_account_impersonation_url": "{account_url}",
                "credential_source": {{"url": "{source_url}"}}
            }}"#
        )
    }

    #[test]
    fn test_parse_credentials_refuses_urls_that_are_not_googles() {
        let source = "https://ci.example/token";
        let sts = "https://sts.googleapis.com/v1/token";
        let account = "https://iamcredentials.googleapis.com/v1/projects/-/serviceAccounts/a:generateAccessToken";

        // sound as it is, and with a regional host
        parse_credentials(&external_account_with(source, sts, account)).expect("should parse");
        parse_credentials(&external_account_with(
            source,
            "https://sts.europe-west2.rep.googleapis.com/v1/token",
            account,
        ))
        .expect("should parse");

        for (raw, expected) in [
            (
                external_account_with("http://ci.example/token", sts, account),
                "`credential_source.url` is not an https URL",
            ),
            (
                external_account_with("not a url", sts, account),
                "`credential_source.url` is not a URL",
            ),
            (
                external_account_with(source, "http://sts.googleapis.com/v1/token", account),
                "`token_url` is not an https URL",
            ),
            (
                external_account_with(source, "https://attacker.example/token", account),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(
                    source,
                    "https://sts.googleapis.com.attacker.example/",
                    account,
                ),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(source, "https://notgoogleapis.com/token", account),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(
                    source,
                    "https://my-bucket.storage.googleapis.com/token",
                    account,
                ),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(source, "https://googleapis.com/token", account),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(source, "https://iamcredentials.googleapis.com/x", account),
                "`token_url` is not a host of sts.googleapis.com",
            ),
            (
                external_account_with(source, sts, "https://sts.googleapis.com/v1/token"),
                "`service_account_impersonation_url` is not a host of iamcredentials.googleapis.com",
            ),
            (
                external_account_with(source, sts, "https://attacker.example/generate"),
                "`service_account_impersonation_url` is not a host of iamcredentials.googleapis.com",
            ),
        ] {
            let error = parse_credentials(&raw).unwrap_err();
            assert!(
                error.to_string().contains(expected),
                "expected `{expected}` in `{error}`"
            );
        }
    }

    #[test]
    fn test_is_host_of_service() {
        for host in [
            "sts.googleapis.com",
            "europe-west2.sts.googleapis.com",
            "europe-west2-sts.googleapis.com",
            "sts.europe-west2.rep.googleapis.com",
            "sts-europe-west2.p.googleapis.com",
        ] {
            assert!(is_host_of_service(host, "sts"), "{host} should pass");
        }
        for host in [
            "",
            "googleapis.com",
            "storage.googleapis.com",
            // a storage bucket named after the service
            "sts.storage.googleapis.com",
            "sts.p.googleapis.com",
            "sts.a.b.googleapis.com",
            "a.b.sts.googleapis.com",
            "stsx.googleapis.com",
            "xsts.googleapis.com",
            "-sts.googleapis.com",
            "sts-.p.googleapis.com",
            ".sts.googleapis.com",
            "sts.googleapis.com.attacker.example",
            "sts.attacker.example",
            "stsgoogleapis.com",
        ] {
            assert!(!is_host_of_service(host, "sts"), "{host} should not pass");
        }
    }
}
