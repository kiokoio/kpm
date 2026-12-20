//! C interface for pulling one version of a package into the local store.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{StringOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::pull_version::{
    blocking_pull_version, blocking_pull_version_core,
};
use std::ffi::c_char;

/// Pulls one version of a package for this machine into the default store, waiting until it
/// is downloaded, checked against its checksum and unpacked. A version already in the store
/// is not pulled again.
///
/// # Arguments
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
/// * `out_path` - where the path of the binary is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_pull_version(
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

/// Pulls one version of a package, with the store, the registry's address and the token
/// given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry, one of the `KPM_PROVIDER_` values
/// * `profile_name` - the name of the profile, or null for the provider's selected profile
/// * `package` - the name of the package
/// * `version` - the version to pull
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
/// * `out_path` - where the path of the binary is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_blocking_pull_version_core(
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

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_ERROR_REQUEST, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, last_error, take_string};
    use std::env::consts::EXE_SUFFIX;
    use std::path::PathBuf;
    use std::ptr::null_mut;

    /// A store holding the profile `test`, and a `kioko-compiler` binary for each version
    /// given.
    fn setup(test_name: &str, versions: &[&str]) -> TestStore {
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
        for version in versions {
            let directory = store.path.join("bin/kioko-compiler").join(version);
            std::fs::create_dir_all(&directory).expect("should create");
            std::fs::write(
                directory.join(format!("kioko-compiler{EXE_SUFFIX}")),
                version,
            )
            .expect("should write");
        }
        store
    }

    /// Pulls `kioko-compiler` at a version from a registry nothing is listening at.
    fn pull(store: &TestStore, profile_name: &str, version: &str) -> (i32, *mut c_char) {
        let mut path = null_mut();
        let status = unsafe {
            kpm_blocking_pull_version_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                c(profile_name).as_ptr(),
                c("kioko-compiler").as_ptr(),
                c(version).as_ptr(),
                c("http://127.0.0.1:9").as_ptr(),
                c("token").as_ptr(),
                &mut path,
            )
        };
        (status, path)
    }

    #[test]
    fn test_pull_of_a_version_already_here_gives_its_path_without_the_registry() {
        let store = setup("bin-pull-here", &["v0.1.2"]);

        let (status, path) = pull(&store, "test", "v0.1.2");

        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(
            PathBuf::from(take_string(path)),
            store.path.join(format!(
                "bin/kioko-compiler/v0.1.2/kioko-compiler{EXE_SUFFIX}"
            ))
        );
    }

    #[test]
    fn test_pull_that_cannot_reach_the_registry_leaves_nothing_behind() {
        let store = setup("bin-pull-unreachable", &[]);

        let (status, path) = pull(&store, "test", "v0.1.2");

        assert_eq!(status, KPM_ERROR_REQUEST);
        assert!(path.is_null());
        assert!(!store.path.join("bin/kioko-compiler").exists());
    }

    #[test]
    fn test_pull_with_a_profile_that_is_not_there_is_not_found() {
        let store = setup("bin-pull-no-profile", &[]);

        let (status, path) = pull(&store, "releases", "v0.1.2");

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(last_error(), "there is no google profile named `releases`");
        assert!(path.is_null());
    }
}
