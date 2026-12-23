//! Uploads files to a generic repository on Google Artifact Registry.
//!
//! An upload is three steps: the registry is told which file is coming and answers with a URL
//! for it, the bytes are sent to that URL, and the registry is asked until it has taken them in.
use crate::{
    models::{
        error::{ModelError, RegistryError},
        profile::Profile,
    },
    pull::google::{
        checks::{CHECKSUM_EXTENSION, fetch_checksum, to_hex},
        package_types::pull_bin::download_file,
        request_meta::base_url_at,
    },
};
use reqwest::{
    Client, Response, StatusCode,
    header::{CONTENT_RANGE, CONTENT_TYPE, LOCATION},
    redirect::Policy,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::time::{Instant, sleep};

/// The type every file is uploaded as.
static MEDIA_TYPE: &str = "application/octet-stream";

/// The code of an operation that failed because the file is already there, `ALREADY_EXISTS`.
static ALREADY_EXISTS: i32 = 6;

/// How long the registry is given to take in a file once it has the bytes.
static OPERATION_TIMEOUT: Duration = Duration::from_secs(300);

/// An error of pushing a package to the registry.
#[derive(Debug)]
pub enum PushError {
    /// The registry could not be reached, or its answer could not be read.
    NetworkError(reqwest::Error),
    /// What is being pushed could not be read or archived.
    FileError(std::io::Error),
    /// What is being pushed is not a whole package.
    Package(ModelError),
    /// The version is already on the registry, where a version never changes.
    AlreadyExists(String),
    /// The registry refused the upload or did not finish it.
    Refused(String),
}

impl From<reqwest::Error> for PushError {
    fn from(value: reqwest::Error) -> Self {
        Self::NetworkError(value)
    }
}

impl From<std::io::Error> for PushError {
    fn from(value: std::io::Error) -> Self {
        Self::FileError(value)
    }
}

impl From<ModelError> for PushError {
    fn from(value: ModelError) -> Self {
        Self::Package(value)
    }
}

impl From<PushError> for RegistryError {
    fn from(value: PushError) -> Self {
        match value {
            PushError::NetworkError(error) => Self::Request(error),
            PushError::FileError(error) => Self::Store(error),
            PushError::Package(error) => Self::Model(error),
            PushError::AlreadyExists(file_name) => Self::AlreadyExists(file_name),
            PushError::Refused(message) => Self::Refused(message),
        }
    }
}

impl std::fmt::Display for PushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PushError::NetworkError(error) => write!(f, "upload failed: {error}"),
            PushError::FileError(error) => write!(f, "could not read what to push: {error}"),
            PushError::Package(ModelError::Binary(message) | ModelError::Bundle(message)) => {
                write!(f, "{message}")
            }
            PushError::AlreadyExists(file_name) => {
                write!(f, "`{file_name}` is already on the registry")
            }
            PushError::Refused(message) => write!(f, "the registry refused the upload: {message}"),
        }
    }
}

impl std::error::Error for PushError {}

/// The version of a package being pushed, and the repository it goes to.
#[derive(Clone, Copy)]
pub struct PushTarget<'a> {
    /// The URL of the registry, `REGISTRY_HOST` outside tests.
    pub host: &'a str,
    /// The Google Cloud project the repository belongs to.
    pub project: &'a str,
    /// The region the repository is in.
    pub location: &'a str,
    /// The name of the repository.
    pub repository: &'a str,
    /// The name of the package.
    pub package: &'a str,
    /// The version of the package.
    pub version: &'a str,
    /// The bearer token for the registry.
    pub token: &'a str,
}

impl<'a> PushTarget<'a> {
    /// Gives the target of a push to the repository a profile points at.
    ///
    /// # Arguments
    /// * `profile` - the profile of the repository
    /// * `package` - the name of the package
    /// * `version` - the version of the package
    /// * `host` - the URL of the registry
    /// * `token` - the bearer token for the registry
    ///
    /// # Returns
    /// The target.
    pub fn from_profile(
        profile: &'a Profile,
        package: &'a str,
        version: &'a str,
        host: &'a str,
        token: &'a str,
    ) -> Self {
        let Profile::Google {
            project,
            location,
            repository,
        } = profile;
        Self {
            host,
            project,
            location,
            repository,
            package,
            version,
            token,
        }
    }

    /// Gives the URL of the repository on a host.
    ///
    /// # Arguments
    /// * `host` - the URL of the registry, or of its uploads
    fn base_at(&self, host: &str) -> String {
        base_url_at(host, self.project, self.location, self.repository)
    }

    /// Gives the URL uploads to the repository start at. It has `/resumable/upload` in front of
    /// the version of the API.
    fn upload_url(&self) -> String {
        let host = match self.host.strip_suffix("/v1") {
            Some(root) => format!("{root}/resumable/upload/v1"),
            None => format!("{}/resumable/upload", self.host),
        };
        format!("{}/genericArtifacts:create", self.base_at(&host))
    }
}

/// The answer to an upload.
#[derive(Deserialize)]
struct UploadResponse {
    /// The work of taking the file in, which goes on after the bytes have arrived.
    operation: Operation,
}

/// Work the registry does after it has answered.
#[derive(Deserialize)]
struct Operation {
    /// The name to ask for the operation by.
    name: String,
    /// Whether the work is over. Left out while it is not.
    #[serde(default)]
    done: bool,
    /// Why the work failed, when it did.
    error: Option<Status>,
}

/// An error as the registry gives it.
#[derive(Deserialize)]
struct Status {
    /// What kind of error it is.
    #[serde(default)]
    code: i32,
    /// The error in words.
    #[serde(default)]
    message: String,
}

/// Pushes an archive and the checksum a pull checks it against.
///
/// The checksum goes first, so an archive is never on the registry without one. When the
/// checksum is already there and is the one of this archive, an earlier push was cut short
/// between the two, and the archive is pushed to finish it.
///
/// # Arguments
/// * `target` - the version being pushed, and where to
/// * `file_name` - the name of the archive on the registry
/// * `archive` - the bytes of the archive
///
/// # Returns
/// Nothing, or an error when the archive is already there or could not be uploaded.
pub async fn push_archive(
    target: &PushTarget<'_>,
    file_name: &str,
    archive: Vec<u8>,
) -> Result<(), PushError> {
    let checksum = to_hex(&Sha256::digest(&archive));
    let checksum_name = format!("{file_name}{CHECKSUM_EXTENSION}");
    // as `sha256sum` writes it
    let checksum_file = format!("{checksum}  {file_name}\n").into_bytes();

    match upload_file(target, &checksum_name, checksum_file).await {
        Err(PushError::AlreadyExists(_)) => {
            let published = fetch_checksum(
                &target.base_at(target.host),
                target.package,
                target.version,
                file_name,
                target.token,
                download_file,
            )
            .await;
            if published.ok() != Some(checksum) {
                return Err(PushError::AlreadyExists(file_name.into()));
            }
        }
        uploaded => uploaded?,
    }
    upload_file(target, file_name, archive).await
}

/// Uploads one file to a version of a package, creating the package and the version when they
/// are not there, and waits until the registry has taken it in.
///
/// # Arguments
/// * `target` - the version the file is of, and where it goes
/// * `file_name` - the name of the file on the registry
/// * `contents` - the bytes of the file
///
/// # Returns
/// Nothing, or an error when the file is already there or could not be uploaded.
async fn upload_file(
    target: &PushTarget<'_>,
    file_name: &str,
    contents: Vec<u8>,
) -> Result<(), PushError> {
    // a resumable upload uses status 308 to say that bytes are missing, not to redirect
    let client = Client::builder().redirect(Policy::none()).build()?;
    let size = contents.len();

    let started = client
        .post(target.upload_url())
        .bearer_auth(target.token)
        .query(&[("uploadType", "resumable")])
        .header("X-Upload-Content-Type", MEDIA_TYPE)
        .header("X-Upload-Content-Length", size)
        .json(&json!({
            "packageId": target.package,
            "versionId": target.version,
            "filename": file_name,
        }))
        .send()
        .await?;
    let started = accepted(started, file_name).await?;
    let session = started
        .headers()
        .get(LOCATION)
        .and_then(|url| url.to_str().ok())
        .ok_or_else(|| PushError::Refused("it gave no URL to send the file to".into()))?;

    let sent = client
        .put(session)
        .bearer_auth(target.token)
        .header(CONTENT_TYPE, MEDIA_TYPE)
        .header(
            CONTENT_RANGE,
            format!("bytes 0-{}/{size}", size.saturating_sub(1)),
        )
        .body(contents)
        .send()
        .await?;
    let uploaded: UploadResponse = accepted(sent, file_name).await?.json().await?;
    finish_operation(&client, target, uploaded.operation, file_name).await
}

/// Waits for an operation to be over, asking the registry less often as time goes on.
///
/// # Arguments
/// * `client` - the client to ask with
/// * `target` - where the file went
/// * `operation` - the operation as the upload gave it
/// * `file_name` - the name of the file, for the error
///
/// # Returns
/// Nothing, or an error when the operation failed or took too long.
async fn finish_operation(
    client: &Client,
    target: &PushTarget<'_>,
    mut operation: Operation,
    file_name: &str,
) -> Result<(), PushError> {
    let url = format!("{}/{}", target.host, operation.name);
    let deadline = Instant::now() + OPERATION_TIMEOUT;
    let mut wait = Duration::from_millis(200);
    while !operation.done {
        if Instant::now() >= deadline {
            return Err(PushError::Refused(format!(
                "it has not finished taking in `{file_name}` after {} seconds",
                OPERATION_TIMEOUT.as_secs()
            )));
        }
        sleep(wait).await;
        wait = (wait * 2).min(Duration::from_secs(5));
        let asked = client.get(&url).bearer_auth(target.token).send().await?;
        operation = accepted(asked, file_name).await?.json().await?;
    }
    match operation.error {
        None => Ok(()),
        Some(error) if error.code == ALREADY_EXISTS => {
            Err(PushError::AlreadyExists(file_name.into()))
        }
        Some(error) => Err(PushError::Refused(error.message)),
    }
}

/// Checks that the registry accepted a request, reading why from the answer when it did not.
///
/// # Arguments
/// * `response` - the registry's answer
/// * `file_name` - the name of the file the request was about, for the error
///
/// # Returns
/// The answer, or an error with the registry's own message.
async fn accepted(response: Response, file_name: &str) -> Result<Response, PushError> {
    /// The body of an answer refusing a request.
    #[derive(Deserialize)]
    struct Refusal {
        error: Status,
    }

    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    if status == StatusCode::CONFLICT {
        return Err(PushError::AlreadyExists(file_name.into()));
    }
    let body = response.text().await.unwrap_or_default();
    Err(PushError::Refused(
        match serde_json::from_str::<Refusal>(&body) {
            Ok(refusal) => format!("{} ({status})", refusal.error.message),
            Err(_) => status.to_string(),
        },
    ))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::pull::google::request_meta::REGISTRY_HOST;
    use crate::test_utils::bin_packages::checksum_file;
    use crate::test_utils::google_registry::StandInRegistry;

    static FILE_NAME: &str = "tools-v0.1.2.tar.gz";

    fn target(host: &str) -> PushTarget<'_> {
        PushTarget {
            host,
            project: "something-123456",
            location: "europe-west2",
            repository: "test",
            package: "tools",
            version: "v0.1.2",
            token: "token",
        }
    }

    #[test]
    fn test_upload_url_is_the_one_google_gives_for_resumable_uploads() {
        assert_eq!(
            target(REGISTRY_HOST).upload_url(),
            "https://artifactregistry.googleapis.com/resumable/upload/v1/projects/\
             something-123456/locations/europe-west2/repositories/test/genericArtifacts:create"
        );
    }

    #[tokio::test]
    async fn test_push_sends_the_checksum_then_the_archive() {
        // not valid UTF-8, so the test fails if the bytes are ever handled as text
        let archive = vec![0x1f, 0x8b, 0x08, 0x00, 0xff, 0xfe, 0x00, 0x42];
        let registry = StandInRegistry::start().await;

        push_archive(&target(&registry.host), FILE_NAME, archive.clone())
            .await
            .expect("should push");

        let checksum_name = format!("tools:v0.1.2:{FILE_NAME}.sha256");
        let archive_name = format!("tools:v0.1.2:{FILE_NAME}");
        assert_eq!(
            registry.uploads(),
            [checksum_name.as_str(), archive_name.as_str()]
        );
        assert_eq!(registry.file(&archive_name), Some(archive.clone()));
        assert_eq!(
            registry.file(&checksum_name),
            Some(checksum_file(&archive, FILE_NAME))
        );
        for request in registry.requests() {
            let request = request.to_ascii_lowercase();
            assert!(request.contains("authorization: bearer token"), "{request}");
        }
        // starting, sending, and asking after an operation that is not over at first
        let first: Vec<String> = registry.requests()[..4]
            .iter()
            .map(|request| request.split(' ').next().expect("a method").to_string())
            .collect();
        assert_eq!(first, ["POST", "PUT", "GET", "GET"]);
        assert!(registry.requests()[1].contains("content-range: bytes 0-85/86"));
    }

    #[tokio::test]
    async fn test_push_of_a_version_already_there_changes_nothing() {
        let registry = StandInRegistry::start().await;
        let target = target(&registry.host);
        push_archive(&target, FILE_NAME, b"first".to_vec())
            .await
            .expect("should push");

        for archive in [b"first".to_vec(), b"second".to_vec()] {
            let error = push_archive(&target, FILE_NAME, archive)
                .await
                .expect_err("should already be there");
            assert!(matches!(error, PushError::AlreadyExists(_)), "{error:?}");
        }

        let archive = registry.file(&format!("tools:v0.1.2:{FILE_NAME}"));
        assert_eq!(archive, Some(b"first".to_vec()));
    }

    #[tokio::test]
    async fn test_push_cut_short_after_the_checksum_is_finished_by_the_same_archive_only() {
        let registry = StandInRegistry::start().await;
        let target = target(&registry.host);
        let checksum = checksum_file(b"first", FILE_NAME);
        upload_file(&target, &format!("{FILE_NAME}.sha256"), checksum)
            .await
            .expect("should upload");
        let archive_name = format!("tools:v0.1.2:{FILE_NAME}");

        push_archive(&target, FILE_NAME, b"second".to_vec())
            .await
            .expect_err("the checksum there is not the one of this archive");
        assert_eq!(registry.file(&archive_name), None);

        push_archive(&target, FILE_NAME, b"first".to_vec())
            .await
            .expect("should finish the push");
        assert_eq!(registry.file(&archive_name), Some(b"first".to_vec()));
    }

    #[tokio::test]
    async fn test_push_gives_the_reason_the_registry_refused_it() {
        let registry = StandInRegistry::start().await;
        let mut target = target(&registry.host);
        target.token = "expired";

        let error = push_archive(&target, FILE_NAME, b"first".to_vec())
            .await
            .expect_err("should be refused");

        assert_eq!(
            error.to_string(),
            "the registry refused the upload: Permission denied. (403 Forbidden)"
        );
    }
}
