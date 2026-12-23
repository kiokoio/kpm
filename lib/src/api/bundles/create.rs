//! C interface for creating the directory of a version of a bundle.
use crate::ffi::errors::guard;
use crate::ffi::strings::{StringOut, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::create::{create_package, create_package_core};
use std::ffi::c_char;

/// Creates the directory of a version of a bundle in the default store. Creating one that
/// is already there is not an error.
///
/// # Arguments
/// * `package` - the name of the bundle
/// * `version` - the version of the bundle
/// * `out_path` - where the path of the directory is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_bundle(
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

/// Creates the directory of a version of a bundle in a store given to it.
///
/// # Arguments
/// * `store` - the store to create the directory in
/// * `package` - the name of the bundle
/// * `version` - the version of the bundle
/// * `out_path` - where the path of the directory is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_bundle_core(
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
