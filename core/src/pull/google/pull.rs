//! Downloads a binary's file from the registry into a local directory.
//!
//! For now we're just handling the downloading of the binaries: the file is not checked against
//! its checksum and is not unpacked.

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

use reqwest::{Client, Response};

// Naming conventions for a binary being pulled from the registry.
//
// package:   the binary's name                         kioko-compiler
// version:   the git tag, `v` included                 v0.1.2
// target:    the triple of the machine pulling         aarch64-apple-darwin
//
// file name: <package>-<version>-<target>.tar.gz       kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz
//            (.zip instead of .tar.gz for a Windows target)
// checksum:  <file name>.sha256                        kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz.sha256
// file id:   <package>:<version>:<file name>           kioko-compiler:v0.1.2:kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz
// download:  {base}/files/<file id>:download?alt=media
//
// targets:   aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu,
//            x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc
/// The parts that name a binary on the registry.
pub struct BinaryMeta {
    /// The version of the package, as tagged on the registry.
    pub version: String,
    /// The name of the package the binary belongs to.
    pub name: String,
    /// The target triple the binary is built for.
    pub target: String,
}

/// The call that asks the registry for a file, passed into [`download_binary`] so a test can
/// stand in for the registry.
///
/// `type DownloadFut = impl AsyncFn(..)` is still unstable, so this is a trait that is
/// implemented for every function matching the signature of [`download_file`].
///
/// # Arguments
/// The arguments of the call, in order:
/// * `base` - the URL of the repository on the registry
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the file to download
/// * `token` - the bearer token for the registry
///
/// # Returns
/// The response holding the file's bytes, or the error of the request.
pub trait DownloadFut:
    AsyncFn(&str, &str, &str, &str, &str) -> Result<Response, reqwest::Error>
{
}
impl<F> DownloadFut for F where
    F: AsyncFn(&str, &str, &str, &str, &str) -> Result<Response, reqwest::Error>
{
}

/// Asks the registry for a file, without reading the body of the response.
///
/// # Arguments
/// * `base` - the URL of the repository on the registry
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the file to download
/// * `token` - the bearer token for the registry
///
/// # Returns
/// The response holding the file's bytes, or an error when the request could not be made or
/// the registry refused it.
pub async fn download_file(
    base: &str,
    package: &str,
    version: &str,
    file_name: &str,
    token: &str,
) -> Result<Response, reqwest::Error> {
    let url = format!("{base}/files/{package}:{version}:{file_name}:download");
    Client::new()
        .get(&url)
        .bearer_auth(token)
        .query(&[("alt", "media")])
        .send()
        .await?
        .error_for_status() // This turns a bad request code into an error
}

/// An error of pulling a binary from the registry.
#[derive(Debug)]
pub enum PullError {
    /// The request could not be made, the registry refused it, or the body stopped arriving.
    NetworkError(reqwest::Error),
    /// The download could not be written to the temporary file or copied to its destination.
    FileError(std::io::Error),
    /// The download does not match its checksum, or the checksum could not be read.
    Checksum(String),
}

impl From<reqwest::Error> for PullError {
    fn from(value: reqwest::Error) -> Self {
        Self::NetworkError(value)
    }
}

impl From<std::io::Error> for PullError {
    fn from(value: std::io::Error) -> Self {
        Self::FileError(value)
    }
}

impl std::fmt::Display for PullError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PullError::NetworkError(error) => write!(f, "download failed: {error}"),
            PullError::FileError(error) => write!(f, "could not write the download: {error}"),
            PullError::Checksum(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for PullError {}

/// Downloads a file from the registry into a directory, keeping the file's name.
///
/// The bytes are streamed to a `.part` file beside the destination and renamed once they have
/// all arrived, so a download that fails part way leaves nothing in the destination.
///
/// # Arguments
/// * `base` - the URL of the repository on the registry
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the file to download
/// * `token` - the bearer token for the registry
/// * `dest_dir` - the directory the file is put in, which has to exist
/// * `api_call` - the call that asks the registry for the file, [`download_file`] outside tests
///
/// # Returns
/// Nothing, or the error of the request or of writing the file.
pub async fn download_binary<T: DownloadFut>(
    base: &str,
    package: &str,
    version: &str,
    file_name: &str,
    token: &str,
    dest_dir: &PathBuf,
    api_call: T,
) -> Result<(), PullError> {
    // get the response
    let mut response = api_call(base, package, version, file_name, token).await?;
    // the part file sits beside the destination, so two downloads never share one and the
    // rename at the end stays on one file system
    let stash_bin_file = dest_dir.join(format!("{file_name}.part"));

    let streamed: Result<(), PullError> = async {
        let mut file = File::create(&stash_bin_file)?;
        // stream chunks over to it
        while let Some(chunk) = response.chunk().await? {
            file.write_all(&chunk)?;
        }
        Ok(())
    }
    .await;
    if streamed.is_err() {
        let _ = std::fs::remove_file(&stash_bin_file);
    }
    streamed?;

    // move it over: the destination has to be a file path, so the file keeps its name in the
    // destination directory
    std::fs::rename(&stash_bin_file, dest_dir.join(file_name))?;

    Ok(())
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::google_serve::serve_once;
    use std::env::temp_dir;
    use std::fs::{create_dir_all, read, remove_dir_all};
    use std::process;

    #[test]
    fn test_to_from_tar() {}

    #[tokio::test]
    async fn test_download_binary() {
        // not valid UTF-8, so the test fails if the bytes are ever handled as text
        let archive: &'static [u8] = &[0x1f, 0x8b, 0x08, 0x00, 0xff, 0xfe, 0x00, 0x42];
        let file_name = "kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz";
        let dest_dir = temp_dir().join(format!("kpm-test-{}-download-binary", process::id()));
        let _ = remove_dir_all(&dest_dir);
        create_dir_all(&dest_dir).expect("should create the destination");
        let (base, server) = serve_once(archive.to_vec()).await;

        download_binary(
            &base,
            "kioko-compiler",
            "v0.1.2",
            file_name,
            "token",
            &dest_dir,
            download_file,
        )
        .await
        .expect("should download the binary");

        let downloaded = read(dest_dir.join(file_name)).expect("should read the download");
        assert_eq!(downloaded, archive);
        assert!(!dest_dir.join(format!("{file_name}.part")).exists());

        let request = server.await.expect("the server should finish");
        assert!(request.starts_with(&format!(
            "GET /files/kioko-compiler:v0.1.2:{file_name}:download?alt=media "
        )));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer token")
        );
        remove_dir_all(&dest_dir).expect("should clean up");
    }
}
