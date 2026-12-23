//! Pulls a version of a bundle from a registry into the local store.
//!
//! The bundle's archive is downloaded into `bundle/<package>/<version>`, checked against the
//! checksum published beside it, unpacked there, and removed. The files the bundle's
//! `manifest.json` lists then have to be there.
use super::create::create_package_core;
use super::delete::delete_package_core;
use crate::{
    api::{bin_packages::pull_version::fetch_archive_core, profiles::get::get_profile_core},
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{bundle::BundleManifest, error::RegistryError, profile::Provider},
    pull::google::{package_types::pull_bundle::bundle_file_name, request_meta::REGISTRY_HOST},
};
use std::path::PathBuf;
use tokio::runtime::Builder;

/// Pulls a version of a bundle from the repository a profile points at, and gives the full
/// path of its directory. A version that is already in the local store is not pulled again.
///
/// The files in the directory are listed by [`BundleManifest::read`].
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

/// Pulls a version of a bundle with the store, the registry and the token given to it, so a
/// test can use a store and a server of its own.
///
/// A pull that fails removes the version's directory again, so a half-pulled version is never
/// left behind.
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
    let version_dir = create_package_core(store, package, version)?;

    // a version on the registry never changes, so one that is already here is used as it is.
    // An archive is removed once it is unpacked, so one still here is from a pull cut short.
    let file_name = bundle_file_name(package, version);
    let cut_short = version_dir.join(&file_name).exists();
    if !cut_short && BundleManifest::read(&version_dir).is_ok() {
        return Ok(version_dir);
    }

    let fetched = fetch_archive_core(
        &profile,
        package,
        version,
        &file_name,
        &version_dir,
        registry_host,
        token,
    )
    .await
    .and_then(|()| Ok(BundleManifest::read(&version_dir)?));

    if let Err(error) = fetched {
        let _ = delete_package_core(store, package, version);
        return Err(error);
    }
    Ok(version_dir)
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
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(pull_version(provider, profile_name, package, version))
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

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::pull_version::unpack_archive_core;
    use crate::models::{binary::BinaryExtension, error::ModelError};
    use crate::test_utils::bin_packages::{checksum_file, tar_gz};
    use crate::test_utils::bundles::{MANIFEST, bundle_archive};
    use crate::test_utils::google_serve::serve_bytes;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::{read, remove_dir_all, write};

    static FILE_NAME: &str = "cad-templates-v0.1.2.tar.gz";

    /// Pulls the bundle the tests use from a host.
    async fn pull(store: &PackageManagerStore, host: &str) -> Result<PathBuf, RegistryError> {
        pull_version_core(
            store,
            Provider::Google,
            None,
            "cad-templates",
            "v0.1.2",
            host,
            "token",
        )
        .await
    }

    #[tokio::test]
    async fn test_pull_downloads_and_unpacks_the_bundle() {
        let store = store_with_profiles("bundle-pull", &["test"], Some("test"));
        let checksum = checksum_file(&bundle_archive(), FILE_NAME);
        let (host, server) = serve_bytes(vec![bundle_archive(), checksum]).await;

        let path = pull(&store, &host).await.expect("should pull");

        assert_eq!(path, store.base_path.join("bundle/cad-templates/v0.1.2"));
        let manifest = BundleManifest::read(&path).expect("should read the manifest");
        let contents: Vec<Vec<u8>> = manifest
            .files
            .iter()
            .map(|file| read(path.join(&file.path)).expect("should read"))
            .collect();
        assert_eq!(contents, [b"a wing", b"a tail", b"a skin"]);
        assert!(!path.join(FILE_NAME).exists());

        // the archive is asked for first, then its checksum
        let requests = server.await.expect("the server should finish");
        let files = "GET /projects/something-123456/locations/europe-west2/repositories/test/files";
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with(&format!(
            "{files}/cad-templates:v0.1.2:{FILE_NAME}:download?alt=media "
        )));
        assert!(requests[1].starts_with(&format!(
            "{files}/cad-templates:v0.1.2:{FILE_NAME}.sha256:download?alt=media "
        )));

        // it is here now, so pulling it again asks an unreachable registry for nothing
        let again = pull(&store, "http://127.0.0.1:1")
            .await
            .expect("should give what is already here");
        assert_eq!(again, path);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_that_was_cut_short_is_pulled_again() {
        let store = store_with_profiles("bundle-pull-cut-short", &["test"], Some("test"));
        let version_dir =
            create_package_core(&store, "cad-templates", "v0.1.2").expect("should create");
        // every file is there, but the archive says the unpacking never finished
        unpack_bundle_into(&version_dir);
        write(version_dir.join("tail/mod.cad"), "the t").expect("should write");
        let checksum = checksum_file(&bundle_archive(), FILE_NAME);
        let (host, _server) = serve_bytes(vec![bundle_archive(), checksum]).await;

        let path = pull(&store, &host).await.expect("should pull");

        assert_eq!(
            read(path.join("tail/mod.cad")).expect("should read"),
            b"a tail"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    /// Leaves a directory as it is part way through a pull, with the archive still in it.
    fn unpack_bundle_into(version_dir: &std::path::Path) {
        let archive = version_dir.join(FILE_NAME);
        write(&archive, bundle_archive()).expect("should write");
        unpack_archive_core(&archive, BinaryExtension::Tar, version_dir).expect("should unpack");
    }

    #[tokio::test]
    async fn test_pull_of_a_bundle_that_is_not_whole_leaves_nothing_behind() {
        let store = store_with_profiles("bundle-pull-not-whole", &["test"], Some("test"));
        for archive in [
            // no manifest, then a manifest listing a file the archive does not hold
            tar_gz(&[("wing/mod.cad", b"the wing")]),
            tar_gz(&[("manifest.json", MANIFEST), ("wing/mod.cad", b"the wing")]),
        ] {
            let checksum = checksum_file(&archive, FILE_NAME);
            let (host, _server) = serve_bytes(vec![archive, checksum]).await;

            let error = pull(&store, &host).await.expect_err("should be rejected");

            assert!(
                matches!(error, RegistryError::Model(ModelError::Bundle(_))),
                "{error:?}"
            );
            assert!(!store.base_path.join("bundle/cad-templates").exists());
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
