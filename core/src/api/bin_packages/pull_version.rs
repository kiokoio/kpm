//! Pulls a version of a binary package from a registry into the local store.
//!
//! The archive for the machine's own target is downloaded into `bin/<package>/<version>`,
//! checked against the checksum published beside it, unpacked there, and removed.
use super::create::create_package_core;
use super::delete::delete_package_core;
use super::yield_path::yield_path_core;
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{
        binary::{BinaryExtension, BinaryMeta, strip_extension},
        error::RegistryError,
        os::OperatingSystem,
        profile::{Profile, Provider},
    },
    pull::google::{
        checks::verify_download,
        package_types::pull_bin::{download_binary, download_file},
        request_meta::{REGISTRY_HOST, base_url_at},
    },
};
use flate2::read::GzDecoder;
use std::fs::File;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use tokio::runtime::Builder;

/// Pulls a version of a package from the repository a profile points at, and gives the full
/// path of its binary. A version that is already in the local store is not pulled again.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
pub async fn pull_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
) -> Result<PathBuf, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => get_google_token().await?.access_token,
    };
    pull_version_core(
        &store,
        provider,
        profile_name,
        package,
        version,
        REGISTRY_HOST,
        &token,
    )
    .await
}

/// Pulls a version of a package with the store, the registry and the token given to it, so a
/// test can use a store and a server of its own.
///
/// A pull that fails removes the version's directory again, so a half-pulled version is never
/// listed.
///
/// # Arguments
/// * `store` - the store to pull into, which also holds the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn pull_version_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    registry_host: &str,
    token: &str,
) -> Result<PathBuf, RegistryError> {
    let profile = get_profile_core(store, provider, profile_name)?;

    // a version on the registry never changes, so one that is already here is used as it is
    if let Ok(path) = yield_path_core(store, package, Some(version)) {
        return Ok(path);
    }

    let os = OperatingSystem::current()?;
    let meta = BinaryMeta {
        version: version.into(),
        package_name: package.into(),
        os,
        package_extension: BinaryExtension::archive_for(os),
    };
    let file_name: String = (&meta).into();
    let version_dir = create_package_core(store, package, version)?;

    let fetched = fetch_archive_core(
        &profile,
        package,
        version,
        &file_name,
        &version_dir,
        registry_host,
        token,
    )
    .await;
    if let Err(error) = fetched {
        let _ = delete_package_core(store, package, version);
        return Err(error);
    }
    Ok(yield_path_core(store, package, Some(version))?)
}

/// Downloads an archive of a package into a directory, checks it against the checksum published
/// beside it, unpacks it there, and removes it. A failure can leave files in the directory.
///
/// # Arguments
/// * `profile` - the profile of the repository the package is in
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `file_name` - the name of the archive on the registry
/// * `destination` - the directory to unpack into, which has to exist
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn fetch_archive_core(
    profile: &Profile,
    package: &str,
    version: &str,
    file_name: &str,
    destination: &PathBuf,
    registry_host: &str,
    token: &str,
) -> Result<(), RegistryError> {
    let (_, extension) = strip_extension(file_name)?;
    let archive = destination.join(file_name);
    match profile {
        Profile::Google {
            project,
            location,
            repository,
        } => {
            let base = base_url_at(registry_host, project, location, repository);
            download_binary(
                &base,
                package,
                version,
                file_name,
                token,
                destination,
                download_file,
            )
            .await?;
            // nothing is unpacked until the archive is known to be the one published
            verify_download(
                &base,
                package,
                version,
                file_name,
                token,
                &archive,
                download_file,
            )
            .await?;
        }
    }
    unpack_archive_core(&archive, extension, destination)?;
    std::fs::remove_file(&archive)?;
    Ok(())
}

/// Unpacks an archive into a directory.
///
/// # Arguments
/// * `archive` - the path of the archive
/// * `extension` - the extension of the archive, which says how it is packed
/// * `destination` - the directory to unpack into
pub fn unpack_archive_core(
    archive: &Path,
    extension: BinaryExtension,
    destination: &Path,
) -> Result<(), Error> {
    match extension {
        BinaryExtension::Tar => {
            let file = File::open(archive)?;
            tar::Archive::new(GzDecoder::new(file)).unpack(destination)
        }
        other => {
            let extension: String = (&other).into();
            Err(Error::new(
                ErrorKind::Unsupported,
                format!("unpacking `{extension}` files is not supported yet"),
            ))
        }
    }
}

/// Blocks on [`pull_version`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
pub fn blocking_pull_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
) -> Result<PathBuf, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => {
            let runtime = Builder::new_current_thread().enable_all().build()?;
            runtime.block_on(get_google_token())?.access_token
        }
    };
    blocking_pull_version_core(
        &store,
        provider,
        profile_name,
        package,
        version,
        REGISTRY_HOST,
        &token,
    )
}

/// Blocks on [`pull_version_core`] on a current-thread runtime of its own, for a caller that has no
/// async runtime. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `store` - the store to pull into, which also holds the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub fn blocking_pull_version_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    registry_host: &str,
    token: &str,
) -> Result<PathBuf, RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(pull_version_core(
        store,
        provider,
        profile_name,
        package,
        version,
        registry_host,
        token,
    ))
}

// MARK:- Tests

// the archives these tests serve are `.tar.gz`, which is not what a Windows machine asks for
#[cfg(all(test, not(windows)))]
mod tests {

    use super::*;
    use crate::test_utils::bin_packages::{
        binary_name, checksum_file, store_with_binaries, tar_gz,
    };
    use crate::test_utils::google_serve::serve_bytes;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::remove_dir_all;
    use tokio::runtime::Runtime;

    /// The name of the archive this machine asks the registry for.
    fn archive_name(package: &str, version: &str) -> String {
        let target: String = (&OperatingSystem::current().expect("a supported machine")).into();
        format!("{package}-{version}-{target}.tar.gz")
    }

    #[test]
    fn test_blocking_pull_needs_no_runtime_of_its_own() {
        let store = store_with_profiles("bin-pull-blocking", &["test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let checksum = checksum_file(&archive, &archive_name("kioko-compiler", "v0.1.2"));
        // the registry stands in on a runtime of its own, since the call under test must not
        // run inside one
        let server_runtime = Runtime::new().expect("should build a runtime");
        let (host, server) = server_runtime.block_on(serve_bytes(vec![archive, checksum]));

        let path = blocking_pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .expect("should pull");

        assert_eq!(
            path,
            store
                .base_path
                .join("bin/kioko-compiler/v0.1.2")
                .join(binary_name("kioko-compiler"))
        );
        assert_eq!(std::fs::read(&path).expect("should read"), b"the compiler");
        let requests = server_runtime
            .block_on(server)
            .expect("the server should finish");
        assert_eq!(requests.len(), 2);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_downloads_and_unpacks_the_binary() {
        let store = store_with_profiles("bin-pull", &["releases", "test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler"), ("README.md", b"notes")]);
        let checksum = checksum_file(&archive, &archive_name("kioko-compiler", "v0.1.2"));
        let (host, server) = serve_bytes(vec![archive, checksum]).await;

        let path = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .await
        .expect("should pull");

        let version_dir = store.base_path.join("bin/kioko-compiler/v0.1.2");
        assert_eq!(path, version_dir.join(binary_name("kioko-compiler")));
        assert_eq!(std::fs::read(&path).expect("should read"), b"the compiler");
        assert!(version_dir.join("README.md").is_file());
        // the archive and its part file are gone once it is unpacked
        let file_name = archive_name("kioko-compiler", "v0.1.2");
        assert!(!version_dir.join(&file_name).exists());
        assert!(!version_dir.join(format!("{file_name}.part")).exists());

        // the archive is asked for first, then its checksum
        let requests = server.await.expect("the server should finish");
        let files = "GET /projects/something-123456/locations/europe-west2/repositories/test/files";
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with(&format!(
            "{files}/kioko-compiler:v0.1.2:{file_name}:download?alt=media "
        )));
        assert!(requests[1].starts_with(&format!(
            "{files}/kioko-compiler:v0.1.2:{file_name}.sha256:download?alt=media "
        )));
        for request in &requests {
            assert!(
                request
                    .to_ascii_lowercase()
                    .contains("authorization: bearer token")
            );
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_pull_keeps_the_binary_executable() {
        use std::os::unix::fs::PermissionsExt;

        let store = store_with_profiles("bin-pull-executable", &["test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let checksum = checksum_file(&archive, &archive_name("kioko-compiler", "v0.1.2"));
        let (host, _server) = serve_bytes(vec![archive, checksum]).await;

        let path = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .await
        .expect("should pull");

        let mode = std::fs::metadata(path)
            .expect("should stat")
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "mode {mode:o} should be executable");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_of_a_version_already_here_makes_no_request() {
        let store = store_with_binaries("bin-pull-already", &[("kioko-compiler", "v0.1.2")]);
        crate::api::profiles::create::create_profile_core(
            store.clone(),
            crate::test_utils::profiles::google_profile("test"),
            "test",
        )
        .expect("should create");

        // nothing listens on this host, so a request would fail
        let path = pull_version_core(
            &store,
            Provider::Google,
            Some("test"),
            "kioko-compiler",
            "v0.1.2",
            "http://127.0.0.1:1",
            "token",
        )
        .await
        .expect("should give what is already here");

        assert_eq!(
            std::fs::read_to_string(path).expect("should read"),
            "v0.1.2"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_that_cannot_unpack_leaves_no_version_behind() {
        let store = store_with_profiles("bin-pull-broken", &["test"], Some("test"));
        // the checksum matches, so it is the unpacking that fails
        let archive = b"this is not an archive".to_vec();
        let checksum = checksum_file(&archive, &archive_name("kioko-compiler", "v0.1.2"));
        let (host, _server) = serve_bytes(vec![archive, checksum]).await;

        let error = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .await
        .expect_err("should fail to unpack");

        assert!(matches!(error, RegistryError::Store(_)), "{error:?}");
        assert!(!store.base_path.join("bin/kioko-compiler").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_of_an_archive_that_differs_from_its_checksum_unpacks_nothing() {
        let store = store_with_profiles("bin-pull-mismatch", &["test"], Some("test"));
        let published = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let tampered = tar_gz(&[("kioko-compiler", b"something else")]);
        let checksum = checksum_file(&published, &archive_name("kioko-compiler", "v0.1.2"));
        let (host, _server) = serve_bytes(vec![tampered, checksum]).await;

        let error = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .await
        .expect_err("should not match the checksum");

        match error {
            RegistryError::Checksum(message) => {
                assert!(message.contains("does not match its checksum"), "{message}");
            }
            other => panic!("expected a checksum error, got {other:?}"),
        }
        assert!(!store.base_path.join("bin/kioko-compiler").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_with_an_unreadable_checksum_unpacks_nothing() {
        let store = store_with_profiles("bin-pull-bad-checksum", &["test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let (host, _server) = serve_bytes(vec![archive, b"not a checksum".to_vec()]).await;

        let error = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &host,
            "token",
        )
        .await
        .expect_err("should not read the checksum");

        assert!(matches!(error, RegistryError::Checksum(_)), "{error:?}");
        assert!(!store.base_path.join("bin/kioko-compiler").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_that_cannot_reach_the_registry_leaves_no_version_behind() {
        let store = store_with_profiles("bin-pull-unreachable", &["test"], Some("test"));

        let error = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            "http://127.0.0.1:1",
            "token",
        )
        .await
        .expect_err("should fail to download");

        assert!(matches!(error, RegistryError::Request(_)), "{error:?}");
        assert!(!store.base_path.join("bin/kioko-compiler").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_without_a_profile_is_an_error() {
        let store = store_with_profiles("bin-pull-no-profile", &["test"], None);

        let error = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            "http://127.0.0.1:1",
            "token",
        )
        .await
        .expect_err("should have no profile to use");

        match error {
            RegistryError::Store(error) => assert_eq!(error.kind(), ErrorKind::NotFound),
            other => panic!("expected a store error, got {other:?}"),
        }
        assert!(!store.base_path.join("bin").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
