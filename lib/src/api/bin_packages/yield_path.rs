//! C interface for the path of a binary in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{StringOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::yield_path::{yield_path, yield_path_core};
use std::ffi::c_char;

/// Gives the full path of a package's binary in the default store, so it can be run directly.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to give the binary of, or null for the latest local version
/// * `out_path` - where the path of the binary is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_yield_path(
    package: *const c_char,
    version: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { optional_str(version, "version") }?;
        out_path.write_path(&yield_path(package, version)?)
    })
}

/// Gives the full path of a package's binary in a store given to it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to give the binary of, or null for the latest local version
/// * `out_path` - where the path of the binary is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_yield_path_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let store = unsafe { store_ref(store) }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { optional_str(version, "version") }?;
        out_path.write_path(&yield_path_core(store, package, version)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, c, last_error, take_string};
    use std::env::consts::EXE_SUFFIX;
    use std::path::PathBuf;
    use std::ptr::null_mut;

    /// A store holding a `kioko-compiler` binary for each version given.
    fn setup(test_name: &str, versions: &[&str]) -> TestStore {
        let store = TestStore::new(test_name);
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

    #[test]
    fn test_yield_path_with_a_null_version_gives_the_latest() {
        let store = setup("bin-yield-latest", &["v0.9.0", "v0.10.0"]);
        let mut path = null_mut();

        let status = unsafe {
            kpm_yield_path_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                std::ptr::null(),
                &mut path,
            )
        };

        assert_eq!(status, KPM_OK);
        assert_eq!(
            PathBuf::from(take_string(path)),
            store.path.join(format!(
                "bin/kioko-compiler/v0.10.0/kioko-compiler{EXE_SUFFIX}"
            ))
        );
    }

    #[test]
    fn test_yield_path_of_a_version_that_is_not_there_is_not_found() {
        let store = setup("bin-yield-missing", &["v0.9.0"]);
        let mut path = null_mut();

        let status = unsafe {
            kpm_yield_path_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                c("v9.9.9").as_ptr(),
                &mut path,
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(
            last_error(),
            "the local package `kioko-compiler` has no version `v9.9.9`"
        );
        assert!(path.is_null());
    }
}
