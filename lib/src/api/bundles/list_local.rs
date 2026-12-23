//! C interface for listing the bundles in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{KpmStringList, ListOut};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::list_local::{list_local_packages, list_local_packages_core};

/// Lists the names of the bundles in the default store, in alphabetical order.
///
/// # Arguments
/// * `out_bundles` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_bundles(out_bundles: *mut KpmStringList) -> i32 {
    guard(|| {
        let out_bundles = unsafe { ListOut::new(out_bundles, "out_bundles") }?;
        out_bundles.write(list_local_packages()?)
    })
}

/// Lists the names of the bundles in a store given to it.
///
/// # Arguments
/// * `store` - the store to list
/// * `out_bundles` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_bundles_core(
    store: *const KpmStore,
    out_bundles: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_bundles = unsafe { ListOut::new(out_bundles, "out_bundles") }?;
        out_bundles.write(list_local_packages_core(unsafe { store_ref(store) }?)?)
    })
}
