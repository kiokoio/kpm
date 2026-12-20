//! C interface for creating the directory of a version of a package.
use crate::ffi::errors::guard;
use crate::ffi::strings::{StringOut, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::create::{create_package, create_package_core};
use std::ffi::c_char;

/// Creates the directory of a version of a package in the default store. Creating one that
/// is already there is not an error.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `out_path` - where the path of the directory is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_package(
    package: *const c_char,
    version: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { required_str(version, "version") }?;
        out_path.write_path(&create_package(package, version)?)
    })
}

/// Creates the directory of a version of a package in a store given to it.
///
/// # Arguments
/// * `store` - the store to create the directory in
/// * `package` - the name of the package
/// * `version` - the version of the package
/// * `out_path` - where the path of the directory is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_package_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let store = unsafe { store_ref(store) }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { required_str(version, "version") }?;
        out_path.write_path(&create_package_core(store, package, version)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_OK};
    use crate::test_utils::{TestStore, c, take_string};
    use std::path::PathBuf;
    use std::ptr::null_mut;

    #[test]
    fn test_create_makes_the_directory_and_gives_its_path() {
        let store = TestStore::new("bin-create");
        let mut path = null_mut();

        let status = unsafe {
            kpm_create_package_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                c("v0.1.2").as_ptr(),
                &mut path,
            )
        };

        assert_eq!(status, KPM_OK);
        let path = PathBuf::from(take_string(path));
        assert_eq!(path, store.path.join("bin/kioko-compiler/v0.1.2"));
        assert!(path.is_dir());
    }

    #[test]
    fn test_create_with_a_name_that_is_a_path_is_an_invalid_argument() {
        let store = TestStore::new("bin-create-bad");
        let mut path = null_mut();

        let status = unsafe {
            kpm_create_package_core(
                store.handle,
                c("../escape").as_ptr(),
                c("v0.1.2").as_ptr(),
                &mut path,
            )
        };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert!(path.is_null());
    }
}
