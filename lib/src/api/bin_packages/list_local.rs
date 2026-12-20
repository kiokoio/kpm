//! C interface for listing the packages in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{KpmStringList, ListOut};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::list_local::{list_local_packages, list_local_packages_core};

/// Lists the names of the packages in the default store, in alphabetical order.
///
/// # Arguments
/// * `out_packages` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_packages(out_packages: *mut KpmStringList) -> i32 {
    guard(|| {
        let out_packages = unsafe { ListOut::new(out_packages, "out_packages") }?;
        out_packages.write(list_local_packages()?)
    })
}

/// Lists the names of the packages in a store given to it.
///
/// # Arguments
/// * `store` - the store to list
/// * `out_packages` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_packages_core(
    store: *const KpmStore,
    out_packages: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_packages = unsafe { ListOut::new(out_packages, "out_packages") }?;
        out_packages.write(list_local_packages_core(unsafe { store_ref(store) }?)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::create::kpm_create_package_core;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_OK};
    use crate::test_utils::{TestStore, c, empty_list, last_error, take_list, take_string};
    use std::ptr::null_mut;

    #[test]
    fn test_list_gives_the_packages_in_order() {
        let store = TestStore::new("bin-list-local");
        for package in ["other", "kioko-compiler"] {
            let mut path = null_mut();
            unsafe {
                kpm_create_package_core(
                    store.handle,
                    c(package).as_ptr(),
                    c("v0.1.2").as_ptr(),
                    &mut path,
                )
            };
            take_string(path);
        }
        let mut packages = empty_list();

        let status = unsafe { kpm_list_local_packages_core(store.handle, &mut packages) };

        assert_eq!(status, KPM_OK);
        assert_eq!(take_list(&mut packages), ["kioko-compiler", "other"]);
    }

    #[test]
    fn test_list_with_nowhere_to_write_is_an_invalid_argument() {
        let store = TestStore::new("bin-list-local-null");

        let status = unsafe { kpm_list_local_packages_core(store.handle, null_mut()) };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`out_packages` is null");
    }
}
