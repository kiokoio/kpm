//! Checks a downloaded file against the checksum published beside it on the registry.
//!
//! Every file on the registry has a `<file name>.sha256` beside it, holding the SHA-256 of the
//! file as hex, optionally followed by the file's name as `sha256sum` writes it.
use super::package_types::pull_bin::{DownloadFut, PullError};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;

/// The extension of a checksum file, added to the name of the file it is the checksum of.
pub static CHECKSUM_EXTENSION: &str = ".sha256";

/// Checks a downloaded file against its checksum on the registry.
///
/// # Arguments
/// * `base` - the URL of the repository on the registry
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the file on the registry, without the checksum extension
/// * `token` - the bearer token for the registry
/// * `downloaded` - the path of the downloaded file
/// * `api_call` - the call that asks the registry for a file
///
/// # Returns
/// Nothing, or an error when the checksum cannot be fetched or read, or the file does not
/// match it.
pub async fn verify_download<T: DownloadFut>(
    base: &str,
    package: &str,
    version: &str,
    file_name: &str,
    token: &str,
    downloaded: &Path,
    api_call: T,
) -> Result<(), PullError> {
    let expected = fetch_checksum(base, package, version, file_name, token, api_call).await?;
    let actual = file_checksum(downloaded)?;
    if actual != expected {
        return Err(PullError::Checksum(format!(
            "`{file_name}` does not match its checksum: expected {expected}, got {actual}"
        )));
    }
    Ok(())
}

/// Fetches the checksum of a file from the registry.
///
/// # Arguments
/// * `base` - the URL of the repository on the registry
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the file on the registry, without the checksum extension
/// * `token` - the bearer token for the registry
/// * `api_call` - the call that asks the registry for a file
///
/// # Returns
/// The checksum as lowercase hex, or an error when it cannot be fetched or read.
pub async fn fetch_checksum<T: DownloadFut>(
    base: &str,
    package: &str,
    version: &str,
    file_name: &str,
    token: &str,
    api_call: T,
) -> Result<String, PullError> {
    let checksum_file = format!("{file_name}{CHECKSUM_EXTENSION}");
    let contents = api_call(base, package, version, &checksum_file, token)
        .await?
        .text()
        .await?;
    parse_checksum(&contents).ok_or_else(|| {
        PullError::Checksum(format!(
            "`{checksum_file}` does not hold a SHA-256 checksum"
        ))
    })
}

/// Reads the checksum out of the contents of a checksum file.
///
/// # Arguments
/// * `contents` - the contents of the checksum file
///
/// # Returns
/// The checksum as lowercase hex, or `None` when the contents do not start with 64 hex digits.
pub fn parse_checksum(contents: &str) -> Option<String> {
    let checksum = contents.split_whitespace().next()?;
    let is_sha256 = checksum.len() == 64 && checksum.chars().all(|digit| digit.is_ascii_hexdigit());
    is_sha256.then(|| checksum.to_ascii_lowercase())
}

/// Works out the SHA-256 of a file, reading it a piece at a time.
///
/// # Arguments
/// * `path` - the path of the file
///
/// # Returns
/// The checksum as lowercase hex, or the error of reading the file.
pub fn file_checksum(path: &Path) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    // fed by hand, since from sha2 0.11 a hasher is no longer a `std::io::Write` to `copy` into
    let mut piece = [0u8; 64 * 1024];
    loop {
        let read = match file.read(&mut piece) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        hasher.update(&piece[..read]);
    }
    Ok(to_hex(&hasher.finalize()))
}

/// Writes bytes out as lowercase hex.
///
/// # Arguments
/// * `bytes` - the bytes to write out
///
/// # Returns
/// Two hex digits per byte.
pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::pull::google::package_types::pull_bin::download_file;
    use crate::test_utils::bin_packages::checksum_file;
    use crate::test_utils::google_serve::serve_once;
    use std::env::temp_dir;
    use std::process;

    /// The SHA-256 of `hello\n`, as `shasum -a 256` gives it.
    static HELLO: &str = "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03";

    /// A file of its own in the temporary directory holding the contents given.
    fn setup(name: &str, contents: &[u8]) -> std::path::PathBuf {
        let path = temp_dir().join(format!("kpm-test-{}-{name}", process::id()));
        std::fs::write(&path, contents).expect("should write");
        path
    }

    #[test]
    fn test_file_checksum_is_the_sha256_as_hex() {
        let path = setup("checks-file", b"hello\n");

        let checksum = file_checksum(&path).expect("should hash");

        assert_eq!(checksum, HELLO);
        std::fs::remove_file(path).expect("should clean up");
    }

    #[test]
    fn test_parse_checksum_reads_what_checksum_tools_write() {
        let upper = HELLO.to_ascii_uppercase();
        for contents in [
            HELLO.to_string(),
            format!("{HELLO}\n"),
            format!("{HELLO}  kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz\n"),
            format!("{HELLO} *kioko-compiler-v0.1.2-x86_64-pc-windows-msvc.zip\r\n"),
            upper,
        ] {
            assert_eq!(
                parse_checksum(&contents),
                Some(HELLO.to_string()),
                "{contents}"
            );
        }
    }

    #[test]
    fn test_parse_checksum_rejects_what_is_not_a_sha256() {
        for contents in [
            "",
            "   ",
            "not a checksum",
            // too short, too long, and the right length with a digit that is not hex
            &HELLO[..63],
            &format!("{HELLO}0"),
            &format!("{}g", &HELLO[..63]),
            // an error page in place of the file
            r#"{"error": {"code": 404}}"#,
        ] {
            assert_eq!(parse_checksum(contents), None, "{contents}");
        }
    }

    #[tokio::test]
    async fn test_verify_download_accepts_a_matching_file() {
        let path = setup("checks-match", b"hello\n");
        let (base, server) = serve_once(checksum_file(b"hello\n", "hello.tar.gz")).await;

        verify_download(
            &base,
            "kioko-compiler",
            "v0.1.2",
            "hello.tar.gz",
            "token",
            &path,
            download_file,
        )
        .await
        .expect("should match");

        let request = server.await.expect("the server should finish");
        assert!(request.starts_with(
            "GET /files/kioko-compiler:v0.1.2:hello.tar.gz.sha256:download?alt=media "
        ));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer token")
        );
        std::fs::remove_file(path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_verify_download_rejects_a_file_that_differs() {
        let path = setup("checks-differs", b"tampered\n");
        let (base, _server) = serve_once(checksum_file(b"hello\n", "hello.tar.gz")).await;

        let error = verify_download(
            &base,
            "kioko-compiler",
            "v0.1.2",
            "hello.tar.gz",
            "token",
            &path,
            download_file,
        )
        .await
        .expect_err("should not match");

        match error {
            PullError::Checksum(message) => {
                assert!(message.contains(&format!("expected {HELLO}")), "{message}");
            }
            other => panic!("expected a checksum error, got {other:?}"),
        }
        std::fs::remove_file(path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_verify_download_rejects_an_unreadable_checksum_file() {
        let path = setup("checks-unreadable", b"hello\n");
        let (base, _server) = serve_once(b"not a checksum".to_vec()).await;

        let error = verify_download(
            &base,
            "kioko-compiler",
            "v0.1.2",
            "hello.tar.gz",
            "token",
            &path,
            download_file,
        )
        .await
        .expect_err("should not read the checksum");

        match error {
            PullError::Checksum(message) => assert_eq!(
                message,
                "`hello.tar.gz.sha256` does not hold a SHA-256 checksum"
            ),
            other => panic!("expected a checksum error, got {other:?}"),
        }
        std::fs::remove_file(path).expect("should clean up");
    }
}
