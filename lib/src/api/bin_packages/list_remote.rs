//! C interface for listing the packages a registry holds.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{KpmStringList, ListOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::list_remote::{
    blocking_list_remote_packages, blocking_list_remote_packages_core,
};
use std::ffi::c_char;

/// Lists the names of the packages in a profile's repository, waiting for the registry to
/// answer. The profile comes from the default store and the token from the user's own login.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `out_packages` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_list_remote_packages(
    provider: u32,
    profile_name: *const c_char,
    out_packages: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_packages = unsafe { ListOut::new(out_packages, "out_packages") }?;
        let profile_name = unsafe { optional_str(profile_name, "profile_name") }?;
        out_packages.write(blocking_list_remote_packages(
            provider_from(provider)?,
            profile_name,
        )?)
    })
}

/// Lists the names of the packages in a profile's repository, with the store, the registry's
/// address and the token given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
/// * `out_packages` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_list_remote_packages_core(
    store: *const KpmStore,
    provider: u32,
    profile_name: *const c_char,
    registry_host: *const c_char,
    token: *const c_char,
    out_packages: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_packages = unsafe { ListOut::new(out_packages, "out_packages") }?;
        out_packages.write(blocking_list_remote_packages_core(
            unsafe { store_ref(store) }?,
            provider_from(provider)?,
            unsafe { optional_str(profile_name, "profile_name") }?,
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
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_ERROR_REQUEST, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, empty_list, last_error, serve, take_list};

    static PACKAGES: &str = r#"{
        "packages": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler"},
            {"name": "projects/p/locations/l/repositories/r/packages/other"}
        ]
    }"#;

    /// A store holding the profile `test`.
    fn setup(test_name: &str) -> TestStore {
        let store = TestStore::new(test_name);
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                c("test").as_ptr(),
            )
        };
        store
    }

    #[test]
    fn test_list_asks_the_registry_and_gives_the_names() {
        let store = setup("bin-remote");
        let (host, server) = serve(vec![PACKAGES]);
        let mut packages = empty_list();

        let status = unsafe {
            kpm_blocking_list_remote_packages_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                c("test").as_ptr(),
                c(&host).as_ptr(),
                c("token").as_ptr(),
                &mut packages,
            )
        };

        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(take_list(&mut packages), ["kioko-compiler", "other"]);
        let requests = server.join().expect("the server should finish");
        assert!(requests[0].starts_with(
            "GET /projects/something-123456/locations/europe-west2/repositories/test/packages"
        ));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("authorization: bearer token")
        );
    }

    #[test]
    fn test_list_with_no_profile_is_not_found() {
        let store = TestStore::new("bin-remote-no-profile");
        let mut packages = empty_list();

        let status = unsafe {
            kpm_blocking_list_remote_packages_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                std::ptr::null(),
                c("http://127.0.0.1:9").as_ptr(),
                c("token").as_ptr(),
                &mut packages,
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(last_error(), "no google profile is selected");
    }

    #[test]
    fn test_list_that_cannot_reach_the_registry_is_a_request_error() {
        let store = setup("bin-remote-unreachable");
        let mut packages = empty_list();

        let status = unsafe {
            kpm_blocking_list_remote_packages_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                c("test").as_ptr(),
                c("http://127.0.0.1:9").as_ptr(),
                c("token").as_ptr(),
                &mut packages,
            )
        };

        assert_eq!(status, KPM_ERROR_REQUEST);
        assert_eq!(packages.len, 0);
    }
}
