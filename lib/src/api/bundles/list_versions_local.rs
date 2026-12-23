//! C interface for listing the versions of a bundle in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{KpmStringList, ListOut, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::list_versions_local::{list_local_versions, list_local_versions_core};
use std::ffi::c_char;

/// Lists the versions of a bundle in the default store.
///
/// # Arguments
/// * `package` - the name of the bundle
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_bundle_versions(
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

/// Lists the versions of a bundle in a store given to it.
///
/// # Arguments
/// * `store` - the store the bundle is in
/// * `package` - the name of the bundle
/// * `out_versions` - where the versions are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_local_bundle_versions_core(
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
