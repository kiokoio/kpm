//! Pulls the latest version of a binary package from a registry into the local store.
use super::list_versions_remote::list_remote_versions_core;
use super::pull_version::pull_version_core;
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{
        error::{ModelError, RegistryError},
        profile::Provider,
        version::latest_version,
    },
    pull::google::request_meta::REGISTRY_HOST,
};
use std::path::PathBuf;
use tokio::runtime::Builder;

/// Pulls the latest version of a package from the repository a profile points at, and gives
/// the full path of its binary.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
pub async fn pull_latest(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
) -> Result<PathBuf, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => get_google_token().await?.access_token,
    };
    pull_latest_core(
        &store,
        provider,
        profile_name,
        package,
        REGISTRY_HOST,
        &token,
    )
    .await
}

/// Pulls the latest version of a package with the store, the registry and the token given to
/// it, so a test can use a store and a server of its own. The registry is asked for the
/// package's versions, and the latest of them is pulled.
///
/// # Arguments
/// * `store` - the store to pull into, which also holds the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn pull_latest_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    registry_host: &str,
    token: &str,
) -> Result<PathBuf, RegistryError> {
    let latest =
        latest_remote_version_core(store, provider, profile_name, package, registry_host, token)
            .await?;
    pull_version_core(
        store,
        provider,
        profile_name,
        package,
        &latest,
        registry_host,
        token,
    )
    .await
}

/// Gives the latest version of a package on the registry, whatever kind of package it is. A
/// package with no versions is an error.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn latest_remote_version_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    registry_host: &str,
    token: &str,
) -> Result<String, RegistryError> {
    let versions =
        list_remote_versions_core(store, provider, profile_name, package, registry_host, token)
            .await?;
    let latest = latest_version(&versions).ok_or_else(|| {
        ModelError::Binary(format!("the registry has no versions of `{package}`"))
    })?;
    Ok(latest.clone())
}

/// Blocks on [`pull_latest`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
pub fn blocking_pull_latest(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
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
    blocking_pull_latest_core(
        &store,
        provider,
        profile_name,
        package,
        REGISTRY_HOST,
        &token,
    )
}

/// Blocks on [`pull_latest_core`] on a current-thread runtime of its own, for a caller that has no
/// async runtime. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `store` - the store to pull into, which also holds the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub fn blocking_pull_latest_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    registry_host: &str,
    token: &str,
) -> Result<PathBuf, RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(pull_latest_core(
        store,
        provider,
        profile_name,
        package,
        registry_host,
        token,
    ))
}

// MARK:- Tests

// the archives these tests serve are `.tar.gz`, which is not what a Windows machine asks for
#[cfg(all(test, not(windows)))]
mod tests {

    use super::*;
    use crate::test_utils::bin_packages::{binary_name, checksum_file, tar_gz};
    use crate::test_utils::google_serve::{serve, serve_bytes};
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::remove_dir_all;
    use tokio::runtime::Runtime;

    // as text `v0.9.0` sorts after `v0.10.0`, so this is the order that catches a text sort
    static VERSIONS: &str = r#"{
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.9.0"},
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.10.0"},
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.2.0"}
        ]
    }"#;

    #[tokio::test]
    async fn test_pull_latest_pulls_the_latest_version_on_the_registry() {
        let store = store_with_profiles("bin-pull-latest", &["test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let target: String =
            (&crate::models::os::OperatingSystem::current().expect("a supported machine")).into();
        let checksum = checksum_file(&archive, &format!("kioko-compiler-v0.10.0-{target}.tar.gz"));
        let (host, server) =
            serve_bytes(vec![VERSIONS.as_bytes().to_vec(), archive, checksum]).await;

        let path = pull_latest_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            &host,
            "token",
        )
        .await
        .expect("should pull");

        assert_eq!(
            path,
            store
                .base_path
                .join("bin/kioko-compiler/v0.10.0")
                .join(binary_name("kioko-compiler"))
        );
        let requests = server.await.expect("the server should finish");
        assert_eq!(requests.len(), 3);
        assert!(requests[0].contains("/repositories/test/packages/kioko-compiler/versions?"));
        assert!(requests[1].contains("/repositories/test/files/kioko-compiler:v0.10.0:"));
        assert!(requests[2].contains(".tar.gz.sha256:download"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_blocking_pull_latest_needs_no_runtime_of_its_own() {
        let store = store_with_profiles("bin-pull-latest-blocking", &["test"], Some("test"));
        let archive = tar_gz(&[("kioko-compiler", b"the compiler")]);
        let target: String =
            (&crate::models::os::OperatingSystem::current().expect("a supported machine")).into();
        let checksum = checksum_file(&archive, &format!("kioko-compiler-v0.10.0-{target}.tar.gz"));
        // the registry stands in on a runtime of its own, since the call under test must not
        // run inside one
        let server_runtime = Runtime::new().expect("should build a runtime");
        let (host, server) = server_runtime.block_on(serve_bytes(vec![
            VERSIONS.as_bytes().to_vec(),
            archive,
            checksum,
        ]));

        let path = blocking_pull_latest_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            &host,
            "token",
        )
        .expect("should pull");

        assert_eq!(
            path,
            store
                .base_path
                .join("bin/kioko-compiler/v0.10.0")
                .join(binary_name("kioko-compiler"))
        );
        let requests = server_runtime
            .block_on(server)
            .expect("the server should finish");
        assert_eq!(requests.len(), 3);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_pull_latest_of_a_package_with_no_versions_is_an_error() {
        let store = store_with_profiles("bin-pull-latest-none", &["test"], Some("test"));
        let (host, _server) = serve(vec![r#"{}"#]).await;

        let error = pull_latest_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            &host,
            "token",
        )
        .await
        .expect_err("should have nothing to pull");

        assert_eq!(
            error.to_string(),
            "the registry has no versions of `kioko-compiler`"
        );
        assert!(!store.base_path.join("bin").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
