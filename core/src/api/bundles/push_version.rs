//! Pushes a directory to a registry as a version of a bundle, where [`super::pull_version`]
//! finds it. The directory is pushed from wherever it is, not from the local store.
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{error::RegistryError, profile::Provider},
    pull::google::request_meta::REGISTRY_HOST,
    push::google::{push_bundle::push_bundle, upload::PushTarget},
};
use std::path::Path;
use tokio::runtime::Builder;

/// Pushes a directory as a version of a bundle to the repository a profile points at. A version
/// that is already on the registry is never replaced.
///
/// With a `manifest.json` in the directory, only the files it lists are pushed. Without one,
/// every file that is not hidden is, and the bundle is given a manifest listing them.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `directory` - the directory to push
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
pub async fn push_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    directory: &Path,
) -> Result<(), RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => get_google_token().await?.access_token,
    };
    push_version_core(
        &store,
        provider,
        profile_name,
        package,
        version,
        directory,
        REGISTRY_HOST,
        &token,
    )
    .await
}

/// Pushes a version of a bundle with the store, the registry and the token given to it, so a
/// test can use a store and a server of its own.
///
/// # Arguments
/// * `store` - the store holding the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `directory` - the directory to push
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
#[allow(clippy::too_many_arguments)]
pub async fn push_version_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    directory: &Path,
    registry_host: &str,
    token: &str,
) -> Result<(), RegistryError> {
    let profile = get_profile_core(store, provider, profile_name)?;
    let target = PushTarget::from_profile(&profile, package, version, registry_host, token);
    Ok(push_bundle(&target, directory).await?)
}

/// Blocks on [`push_version`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `directory` - the directory to push
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
pub fn blocking_push_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    directory: &Path,
) -> Result<(), RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(push_version(
        provider,
        profile_name,
        package,
        version,
        directory,
    ))
}

/// Blocks on [`push_version_core`] on a current-thread runtime of its own, for a caller that has no
/// async runtime. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `store` - the store holding the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `directory` - the directory to push
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
#[allow(clippy::too_many_arguments)]
pub fn blocking_push_version_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    directory: &Path,
    registry_host: &str,
    token: &str,
) -> Result<(), RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(push_version_core(
        store,
        provider,
        profile_name,
        package,
        version,
        directory,
        registry_host,
        token,
    ))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bundles::pull_version::blocking_pull_version_core;
    use crate::test_utils::google_registry::StandInRegistry;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::{create_dir_all, read, remove_dir_all, write};
    use tokio::runtime::Runtime;

    // the profile is looked up as it is for binaries, whose tests cover the ways that fails
    #[test]
    fn test_a_pushed_directory_can_be_pulled() {
        let store = store_with_profiles("bundle-push", &["test"], Some("test"));
        let directory = store.base_path.join("to-push");
        create_dir_all(directory.join("wing")).expect("should create");
        write(directory.join("wing/mod.cad"), "a wing").expect("should write");
        let server_runtime = Runtime::new().expect("should build a runtime");
        let registry = server_runtime.block_on(StandInRegistry::start());

        blocking_push_version_core(
            &store,
            Provider::Google,
            None,
            "cad-templates",
            "v0.1.2",
            &directory,
            &registry.host,
            "token",
        )
        .expect("should push");
        let pulled = blocking_pull_version_core(
            &store,
            Provider::Google,
            None,
            "cad-templates",
            "v0.1.2",
            &registry.host,
            "token",
        )
        .expect("should pull what was pushed");

        assert_eq!(pulled, store.base_path.join("bundle/cad-templates/v0.1.2"));
        assert_eq!(
            read(pulled.join("wing/mod.cad")).expect("should read"),
            b"a wing"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
