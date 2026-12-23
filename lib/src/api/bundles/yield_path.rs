//! C interface for the path of a file of a bundle in the local store.
use crate::ffi::errors::guard;
use crate::ffi::strings::{StringOut, optional_str, required_str};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::yield_path::{yield_path, yield_path_core};
use std::ffi::c_char;

/// Gives the full path of a file of a bundle in the default store, looked up in its
/// `manifest.json`.
///
/// # Arguments
/// * `package` - the name of the bundle
/// * `version` - the version to look in, or null for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `out_path` - where the path of the file is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_yield_bundle_path(
    package: *const c_char,
    version: *const c_char,
    file_name: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { optional_str(version, "version") }?;
        let file_name = unsafe { required_str(file_name, "file_name") }?;
        out_path.write_path(&yield_path(package, version, file_name)?)
    })
}

/// Gives the full path of a file of a bundle in a store given to it.
///
/// # Arguments
/// * `store` - the store the bundle is in
/// * `package` - the name of the bundle
/// * `version` - the version to look in, or null for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `out_path` - where the path of the file is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_yield_bundle_path_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
    file_name: *const c_char,
    out_path: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        let store = unsafe { store_ref(store) }?;
        let package = unsafe { required_str(package, "package") }?;
        let version = unsafe { optional_str(version, "version") }?;
        let file_name = unsafe { required_str(file_name, "file_name") }?;
        out_path.write_path(&yield_path_core(store, package, version, file_name)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, add_bundle, c, last_error, take_string};
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};

    #[test]
    fn test_yield_path_finds_the_file_in_the_latest_version() {
        let store = TestStore::new("bundle-yield");
        add_bundle(&store, "v0.9.0");
        let newest = add_bundle(&store, "v0.10.0");

        for (file_name, expected) in [("notes.txt", "docs/notes.txt"), ("b/convert", "b/convert")] {
            let mut path = null_mut();
            let status = unsafe {
                kpm_yield_bundle_path_core(
                    store.handle,
                    c("tools").as_ptr(),
                    null(),
                    c(file_name).as_ptr(),
                    &mut path,
                )
            };
            assert_eq!(status, KPM_OK, "{}", last_error());
            assert_eq!(PathBuf::from(take_string(path)), newest.join(expected));
        }
    }

    #[test]
    fn test_yield_path_that_finds_no_one_file_says_why() {
        let store = TestStore::new("bundle-yield-errors");
        add_bundle(&store, "v0.1.2");
        let (nope, convert) = (c("nope"), c("convert"));

        for (file_name, expected, message) in [
            (null(), KPM_ERROR_INVALID_ARGUMENT, "`file_name` is null"),
            (
                nope.as_ptr(),
                KPM_ERROR_NOT_FOUND,
                "the local bundle `tools` has no file `nope`",
            ),
            (
                convert.as_ptr(),
                KPM_ERROR_INVALID_ARGUMENT,
                "the local bundle `tools` has more than one file `convert`, ask for one by its \
                 path: a/convert, b/convert",
            ),
        ] {
            let mut path = null_mut();
            let status = unsafe {
                kpm_yield_bundle_path_core(
                    store.handle,
                    c("tools").as_ptr(),
                    c("v0.1.2").as_ptr(),
                    file_name,
                    &mut path,
                )
            };
            assert_eq!(status, expected);
            assert_eq!(last_error(), message);
            assert!(path.is_null());
        }
    }
}
