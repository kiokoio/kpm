//! Pushes a version of a binary package to a registry, where [`super::pull_version`] finds it.
//!
//! A version holds one binary for each operating system, so a package built for several is
//! pushed once for each. The binary is pushed from wherever it was built, not from the local
//! store.
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{error::RegistryError, os::OperatingSystem, profile::Provider},
    pull::google::request_meta::REGISTRY_HOST,
    push::google::{push_bin::push_binary, upload::PushTarget},
};
use std::path::Path;
use tokio::runtime::Builder;

/// Pushes the binary of a package for one operating system to the repository a profile points at.
/// A binary that is already on the registry is never replaced.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `os` - the operating system the binary is built for, which need not be this machine's
/// * `binary` - the path of the binary, whose file name does not have to be the package's
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
pub async fn push_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    os: OperatingSystem,
    binary: &Path,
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
        os,
        binary,
        REGISTRY_HOST,
        &token,
    )
    .await
}

/// Pushes a version of a binary package with the store, the registry and the token given to it, so a
/// test can use a store and a server of its own.
///
/// # Arguments
/// * `store` - the store holding the profile
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `os` - the operating system the binary is built for, which need not be this machine's
/// * `binary` - the path of the binary, whose file name does not have to be the package's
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
    os: OperatingSystem,
    binary: &Path,
    registry_host: &str,
    token: &str,
) -> Result<(), RegistryError> {
    let profile = get_profile_core(store, provider, profile_name)?;
    let target = PushTarget::from_profile(&profile, package, version, registry_host, token);
    Ok(push_binary(&target, os, binary).await?)
}

/// Blocks on [`push_version`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `os` - the operating system the binary is built for, which need not be this machine's
/// * `binary` - the path of the binary, whose file name does not have to be the package's
///
/// # Returns
/// Nothing, or an error when there is no profile to use, what is at the path cannot be pushed,
/// the version is already on the registry, or the registry could not be reached or refused it.
pub fn blocking_push_version(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    version: &str,
    os: OperatingSystem,
    binary: &Path,
) -> Result<(), RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(push_version(
        provider,
        profile_name,
        package,
        version,
        os,
        binary,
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
/// * `os` - the operating system the binary is built for, which need not be this machine's
/// * `binary` - the path of the binary, whose file name does not have to be the package's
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
    os: OperatingSystem,
    binary: &Path,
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
        os,
        binary,
        registry_host,
        token,
    ))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::google_registry::StandInRegistry;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::{remove_dir_all, write};
    use std::io::ErrorKind;
    use tokio::runtime::Runtime;

    /// Pushes the binary the tests use for a Mac.
    fn push(
        store: &PackageManagerStore,
        profile_name: Option<&str>,
        host: &str,
    ) -> Result<(), RegistryError> {
        blocking_push_version_core(
            store,
            Provider::Google,
            profile_name,
            "kioko-compiler",
            "v0.1.2",
            OperatingSystem::MacArm,
            &store.base_path.join("build-output"),
            host,
            "token",
        )
    }

    #[test]
    fn test_push_goes_to_the_repository_of_the_profile_once() {
        // the registry only knows the repository `test`, so the other profile is refused
        let store = store_with_profiles("bin-push", &["releases", "test"], Some("test"));
        write(store.base_path.join("build-output"), "the compiler").expect("should write");
        // the registry stands in on a runtime of its own, since the call under test must not
        // run inside one
        let server_runtime = Runtime::new().expect("should build a runtime");
        let registry = server_runtime.block_on(StandInRegistry::start());

        let error = push(&store, Some("releases"), &registry.host).expect_err("no such repository");
        assert!(matches!(error, RegistryError::Refused(_)), "{error:?}");
        assert!(registry.uploads().is_empty());

        push(&store, None, &registry.host).expect("should push");
        let archive = "kioko-compiler:v0.1.2:kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz";
        assert_eq!(
            registry.uploads(),
            [format!("{archive}.sha256"), archive.to_string()]
        );

        let error = push(&store, None, &registry.host).expect_err("should already be there");
        assert!(
            matches!(error, RegistryError::AlreadyExists(_)),
            "{error:?}"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_push_without_a_profile_or_a_binary_is_not_found() {
        let store = store_with_profiles("bin-push-not-found", &["test"], None);

        // nothing listens on this host, so a request would be the error instead
        for (profile_name, missing) in [(None, "profile"), (Some("test"), "binary")] {
            match push(&store, profile_name, "http://127.0.0.1:1") {
                Err(RegistryError::Store(error)) => {
                    assert_eq!(error.kind(), ErrorKind::NotFound);
                    assert!(error.to_string().contains(missing), "{error}");
                }
                other => panic!("expected a store error, got {other:?}"),
            }
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
