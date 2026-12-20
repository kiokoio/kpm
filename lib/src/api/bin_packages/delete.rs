//! C interface for deleting a version of a package from the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::delete::{delete_package, delete_package_core};
use std::ffi::c_char;

/// Deletes a version of a package from the default store. When it is the package's last
/// version, the package's own directory goes too.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to delete
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_package(package: *const c_char, version: *const c_char) -> i32 {
    guard(|| {
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { required_str(version, "version") }?;
        Ok(delete_package(package, version)?)
    })
}

/// Deletes a version of a package from a store given to it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to delete
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_package_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
) -> i32 {
    guard(|| {
        let store = unsafe { store_ref(store) }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { required_str(version, "version") }?;
        Ok(delete_package_core(store, package, version)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::create::kpm_create_package_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, c, take_string};
    use std::ptr::null_mut;

    #[test]
    fn test_delete_removes_the_version() {
        let store = TestStore::new("bin-delete");
        let (package, version) = (c("kioko-compiler"), c("v0.1.2"));
        let mut path = null_mut();
        unsafe {
            kpm_create_package_core(store.handle, package.as_ptr(), version.as_ptr(), &mut path)
        };
        take_string(path);

        let status =
            unsafe { kpm_delete_package_core(store.handle, package.as_ptr(), version.as_ptr()) };

        assert_eq!(status, KPM_OK);
        assert!(!store.path.join("bin/kioko-compiler").exists());
    }

    #[test]
    fn test_delete_of_a_package_that_is_not_there_is_not_found() {
        let store = TestStore::new("bin-delete-missing");

        let status = unsafe {
            kpm_delete_package_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                c("v0.1.2").as_ptr(),
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
    }
}
