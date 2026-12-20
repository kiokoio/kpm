//! C interface for listing the versions of a package in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{KpmStringList, ListOut, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::list_versions_local::{
    list_local_versions, list_local_versions_core,
};
use std::ffi::c_char;

/// Lists the versions of a package in the default store.
///
/// # Arguments
/// * `package` - the name of the package
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_versions(
    package: *const c_char,
    out_versions: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_versions = unsafe { ListOut::new(out_versions, "out_versions") }?;
        out_versions.write(list_local_versions(unsafe {
            required_str(package, "package")
        }?)?)
    })
}

/// Lists the versions of a package in a store given to it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_versions_core(
    store: *const KpmStore,
    package: *const c_char,
    out_versions: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_versions = unsafe { ListOut::new(out_versions, "out_versions") }?;
        let store = unsafe { store_ref(store) }?;
        let package = unsafe { required_str(package, "package") }?;
        out_versions.write(list_local_versions_core(store, package)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::create::kpm_create_package_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, c, empty_list, last_error, take_list, take_string};
    use std::ptr::null_mut;

    #[test]
    fn test_list_gives_the_versions_of_the_package() {
        let store = TestStore::new("bin-versions-local");
        let package = c("kioko-compiler");
        for version in ["v0.1.1", "v0.1.2"] {
            let mut path = null_mut();
            unsafe {
                kpm_create_package_core(
                    store.handle,
                    package.as_ptr(),
                    c(version).as_ptr(),
                    &mut path,
                )
            };
            take_string(path);
        }
        let mut versions = empty_list();

        let status =
            unsafe { kpm_list_local_versions_core(store.handle, package.as_ptr(), &mut versions) };

        assert_eq!(status, KPM_OK);
        let mut versions = take_list(&mut versions);
        versions.sort();
        assert_eq!(versions, ["v0.1.1", "v0.1.2"]);
    }

    #[test]
    fn test_list_of_a_package_that_is_not_there_is_not_found() {
        let store = TestStore::new("bin-versions-local-missing");
        let mut versions = empty_list();

        let status = unsafe {
            kpm_list_local_versions_core(store.handle, c("kioko-compiler").as_ptr(), &mut versions)
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(
            last_error(),
            "there is no local package named `kioko-compiler`"
        );
        assert_eq!(versions.len, 0);
    }
}
