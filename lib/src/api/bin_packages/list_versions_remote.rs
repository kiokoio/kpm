//! C interface for listing the versions of a package a registry holds.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{KpmStringList, ListOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::list_versions_remote::{
    blocking_list_remote_versions, blocking_list_remote_versions_core,
};
use std::ffi::c_char;

/// Lists the versions of a package in a profile's repository, waiting for the registry to
/// answer. The profile comes from the default store and the token from the user's own login.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_list_remote_versions(
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    out_versions: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_versions = unsafe { ListOut::new(out_versions, "out_versions") }?;
        out_versions.write(blocking_list_remote_versions(
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
        )?)
    })
}

/// Lists the versions of a package in a profile's repository, with the store, the registry's
/// address and the token given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_list_remote_versions_core(
    store: *const KpmStore,
    provider: u32,
    profile_name: *const c_char,
    package: *const c_char,
    registry_host: *const c_char,
    token: *const c_char,
    out_versions: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_versions = unsafe { ListOut::new(out_versions, "out_versions") }?;
        out_versions.write(blocking_list_remote_versions_core(
            unsafe { store_ref(store) }?,
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
            unsafe { required_str(package, "package") }?,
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
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, empty_list, last_error, serve, take_list};

    static VERSIONS: &str = r#"{
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.1"},
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.2"}
        ]
    }"#;

    #[test]
    fn test_list_asks_the_registry_and_gives_the_versions() {
        let store = TestStore::new("bin-remote-versions");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                c("test").as_ptr(),
            )
        };
        let (host, server) = serve(vec![VERSIONS]);
        let mut versions = empty_list();

        let status = unsafe {
            kpm_blocking_list_remote_versions_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                c("test").as_ptr(),
                c("kioko-compiler").as_ptr(),
                c(&host).as_ptr(),
                c("token").as_ptr(),
                &mut versions,
            )
        };

        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(take_list(&mut versions), ["v0.1.1", "v0.1.2"]);
        let requests = server.join().expect("the server should finish");
        assert!(requests[0].contains("/repositories/test/packages/kioko-compiler/versions"));
    }

    #[test]
    fn test_list_with_a_null_package_is_an_invalid_argument() {
        let store = TestStore::new("bin-remote-versions-null");
        let mut versions = empty_list();

        let status = unsafe {
            kpm_blocking_list_remote_versions_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                std::ptr::null(),
                std::ptr::null(),
                c("http://127.0.0.1:9").as_ptr(),
                c("token").as_ptr(),
                &mut versions,
            )
        };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`package` is null");
    }
}
