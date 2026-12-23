//! C interface for pushing a version of a bundle to a registry.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::push_version::{blocking_push_version, blocking_push_version_core};
use std::ffi::c_char;
use std::path::Path;

/// Pushes a directory to a registry as a version of a bundle, waiting until the registry has
/// it. A version already there is never replaced.
///
/// With a `manifest.json` in the directory, only the files it lists are pushed. Without one,
/// every file that is not hidden is, and the bundle is given a manifest listing them.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the bundle
/// * `version` - the version to push
/// * `directory` - the path of the directory
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_push_bundle_version(
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    directory: *const c_char,
) -> i32 {
    guard(|| {
        Ok(blocking_push_version(
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
            unsafe { required_str(version, "version") }?,
            Path::new(unsafe { required_str(directory, "directory") }?),
        )?)
    })
}

/// Pushes a version of a bundle, with the store, the registry's address and the token given to
/// it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the bundle
/// * `version` - the version to push
/// * `directory` - the path of the directory
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_push_bundle_version_core(
    store: *const KpmStore,
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    directory: *const c_char,
    registry_host: *const c_char,
    token: *const c_char,
) -> i32 {
    guard(|| {
        Ok(blocking_push_version_core(
            unsafe { store_ref(store) }?,
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
            unsafe { required_str(version, "version") }?,
            Path::new(unsafe { required_str(directory, "directory") }?),
            unsafe { required_str(registry_host, "registry_host") }?,
            unsafe { required_str(token, "token") }?,
        )?)
    })
}
