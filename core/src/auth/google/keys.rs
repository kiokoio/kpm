//! Where Google's application default credentials file lives on each operating system.
//!
//! The file is written once by `gcloud auth application-default login`. Its location is a
//! directory taken from an environment variable plus a fixed path under it, so the full path
//! is `$CREDENTIALS_BASE_ENV/CREDENTIALS_RELATIVE_PATH`.

use serde::Deserialize;
use std::io::ErrorKind;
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

pub type CredentialsResult = Result<Option<AuthorizedUserCredentials>, std::io::Error>;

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
    let credendials: AuthorizedUserCredentials = serde_json::from_str(&raw_data)?;
    Ok(Some(credendials))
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

        assert_eq!(outcome.expect("should be there").client_id, "id");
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
            "quota_project_id": "development-513611",
            "refresh_token": "refresh",
            "type": "authorized_user",
            "universe_domain": "googleapis.com"
        }"#;
        let parsed: AuthorizedUserCredentials = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.credential_type, AUTHORIZED_USER_TYPE);
        assert_eq!(parsed.client_id, "id.apps.googleusercontent.com");
        assert_eq!(parsed.client_secret, "secret");
        assert_eq!(parsed.refresh_token, "refresh");
        assert_eq!(
            parsed.quota_project_id.as_deref(),
            Some("development-513611")
        );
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
}
