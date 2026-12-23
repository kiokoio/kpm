//! C interface for pushing a version of a package to a registry.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{optional_str, required_str};
use crate::ffi::target::target_from;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::push_version::{
    blocking_push_version, blocking_push_version_core,
};
use std::ffi::c_char;
use std::path::Path;

/// Pushes a binary to a registry as a version of a package, waiting until the registry has it.
/// A version holds one binary for each target, and one already there is never replaced.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `target` - the machine the binary was built for, such as `aarch64-apple-darwin`, or null
///   for this machine's own
/// * `binary` - the path of the binary
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_push_version(
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    target: *const c_char,
    binary: *const c_char,
) -> i32 {
    guard(|| {
        Ok(blocking_push_version(
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
            unsafe { required_str(version, "version") }?,
            target_from(unsafe { optional_str(target, "target") }?)?,
            Path::new(unsafe { required_str(binary, "binary") }?),
        )?)
    })
}

/// Pushes a version of a package, with the store, the registry's address and the token given to
/// it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to push
/// * `target` - the machine the binary was built for, such as `aarch64-apple-darwin`, or null
///   for this machine's own
/// * `binary` - the path of the binary
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_push_version_core(
    store: *const KpmStore,
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    version: *const c_char,
    target: *const c_char,
    binary: *const c_char,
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
            target_from(unsafe { optional_str(target, "target") }?)?,
            Path::new(unsafe { required_str(binary, "binary") }?),
            unsafe { required_str(registry_host, "registry_host") }?,
            unsafe { required_str(token, "token") }?,
        )?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{
        KPM_ERROR_INVALID_ARGUMENT, KPM_ERROR_NOT_FOUND, KPM_ERROR_REQUEST, KPM_ERROR_UNSUPPORTED,
    };
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, last_error};
    use std::ptr::null;

    // a push that works is tested in the wrappers, whose stand-in registries take uploads
    #[test]
    fn test_push_gives_the_status_of_what_went_wrong() {
        let store = TestStore::new("bin-push");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                c("test").as_ptr(),
            )
        };
        let binary = store.path.join("build-output");
        std::fs::write(&binary, "binary").expect("should write");
        let binary = c(binary.to_str().expect("UTF-8"));
        let nope = c("nope");
        let linux = c("x86_64-unknown-linux-gnu");
        let windows = c("x86_64-pc-windows-msvc");

        for (target, path, status, message) in [
            // nothing is listening, so getting as far as asking is as far as this goes
            (
                linux.as_ptr(),
                binary.as_ptr(),
                KPM_ERROR_REQUEST,
                "request to the registry",
            ),
            (
                linux.as_ptr(),
                nope.as_ptr(),
                KPM_ERROR_NOT_FOUND,
                "no binary at `nope`",
            ),
            (
                linux.as_ptr(),
                null(),
                KPM_ERROR_INVALID_ARGUMENT,
                "`binary` is null",
            ),
            (
                nope.as_ptr(),
                binary.as_ptr(),
                KPM_ERROR_INVALID_ARGUMENT,
                "target nope",
            ),
            (
                windows.as_ptr(),
                binary.as_ptr(),
                KPM_ERROR_UNSUPPORTED,
                "not supported yet",
            ),
        ] {
            let given = unsafe {
                kpm_blocking_push_version_core(
                    store.handle,
                    KPM_PROVIDER_GOOGLE,
                    c("test").as_ptr(),
                    c("kioko-compiler").as_ptr(),
                    c("v0.1.2").as_ptr(),
                    target,
                    path,
                    c("http://127.0.0.1:9").as_ptr(),
                    c("token").as_ptr(),
                )
            };
            assert_eq!(given, status, "{}", last_error());
            assert!(last_error().contains(message), "{}", last_error());
        }
    }
}
