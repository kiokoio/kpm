//! C interface for pulling one version of a bundle into the local store.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{StringOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::pull_version::{blocking_pull_version, blocking_pull_version_core};
use std::ffi::c_char;

/// Pulls one version of a bundle into the default store, waiting until it is downloaded,
/// checked against its checksum and unpacked. A version already in the store is not pulled
/// again.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the bundle
/// * `version` - the version to pull
/// * `out_path` - where the path of the directory of the bundle is written; free it with
///   `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_pull_bundle_version(
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        out_path.write_path(&blocking_pull_version(
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
            unsafe { required_str(version, "version") }?,
        )?)
    })
}

/// Pulls one version of a bundle, with the store, the registry's address and the token
/// given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the bundle
/// * `version` - the version to pull
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
/// * `out_path` - where the path of the directory of the bundle is written; free it with
///   `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_pull_bundle_version_core(
    store: *const KpmStore,
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    registry_host: *const c_char,
    token: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        out_path.write_path(&blocking_pull_version_core(
            unsafe { store_ref(store) }?,
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
            unsafe { required_str(version, "version") }?,
            unsafe { required_str(registry_host, "registry_host") }?,
            unsafe { required_str(token, "token") }?,
        )?)
    })
}
