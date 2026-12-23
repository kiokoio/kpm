//! C interface for deleting a version of a bundle from the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::delete::{delete_package, delete_package_core};
use std::ffi::c_char;

/// Deletes a version of a bundle from the default store. When it is the bundle's last
/// version, the bundle's own directory goes too.
///
/// # Arguments
/// * `package` - the name of the bundle
/// * `version` - the version to delete
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_bundle(package: *const c_char, version: *const c_char) -> i32 {
    guard(|| {
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { required_str(version, "version") }?;
        Ok(delete_package(package, version)?)
    })
}

/// Deletes a version of a bundle from a store given to it.
///
/// # Arguments
/// * `store` - the store the bundle is in
/// * `package` - the name of the bundle
/// * `version` - the version to delete
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_bundle_core(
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
