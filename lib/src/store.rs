//! The store handle the `_core` C functions take, so a caller can keep its binaries and
//! profiles somewhere of its own.
use crate::ffi::errors::{FfiError, guard};
use crate::ffi::strings::{StringOut, required_str};
use kpm_core::local_store::dirs::PackageManagerStore;
use std::ffi::c_char;
use std::path::PathBuf;
use std::ptr::null_mut;

/// A store, as C holds it. C only ever sees a pointer to one.
pub struct KpmStore(pub PackageManagerStore);

/// Reads the store C passed in.
///
/// # Arguments
/// * `store` - the handle from C
///
/// # Returns
/// The store, or an error when the handle is null.
///
/// # Safety
/// `store` must be null or a handle this library gave out that has not been freed, and it
/// must outlive `'a`.
pub unsafe fn store_ref<'a>(store: *const KpmStore) -> Result<&'a PackageManagerStore, FfiError> {
    unsafe { store.as_ref() }
        .map(|handle| &handle.0)
        .ok_or_else(|| FfiError::invalid_argument("`store` is null".into()))
}

/// Takes the place C gave to write a store handle to, sets it to null, and gives a way to fill
/// it in.
///
/// # Safety
/// `out` must be null or point at a `KpmStore *` that can be written until the call returns.
unsafe fn give_store(
    out: *mut *mut KpmStore,
    store: impl FnOnce() -> Result<PackageManagerStore, FfiError>,
) -> Result<(), FfiError> {
    if out.is_null() {
        return Err(FfiError::invalid_argument("`out_store` is null".into()));
    }
    unsafe { *out = null_mut() };
    let handle = Box::new(KpmStore(store()?));
    unsafe { *out = Box::into_raw(handle) };
    Ok(())
}

/// Opens the default store: the directory `KPM_HOME` names, else the usual place for this
/// platform. This is the store the functions without `_core` use.
///
/// # Arguments
/// * `out_store` - where the handle is written; free it with `kpm_store_free`
///
/// # Safety
/// `out_store` must be null or point at a `KpmStore *` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_store_new(out_store: *mut *mut KpmStore) -> i32 {
    guard(|| unsafe { give_store(out_store, || Ok(PackageManagerStore::new()?)) })
}

/// Opens a store at a directory of the caller's choosing. Nothing is created until the store
/// is written to.
///
/// # Arguments
/// * `base_path` - the directory of the store
/// * `out_store` - where the handle is written; free it with `kpm_store_free`
///
/// # Safety
/// `base_path` must be null or a NUL-terminated string, and `out_store` null or a
/// `KpmStore *` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_store_at(
    base_path: *const c_char,
    out_store: *mut *mut KpmStore,
) -> i32 {
    guard(|| unsafe {
        give_store(out_store, || {
            let base_path = PathBuf::from(required_str(base_path, "base_path")?);
            Ok(PackageManagerStore { base_path })
        })
    })
}

/// Gives the directory of a store.
///
/// # Arguments
/// * `store` - the store
/// * `out_path` - where the path is written; free it with `kpm_string_free`
///
/// # Safety
/// `store` must be null or a live handle, and `out_path` null or a `char *` that can be
/// written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_store_path(store: *const KpmStore, out_path: *mut *mut c_char) -> i32 {
    guard(|| {
        let out_path = unsafe { StringOut::new(out_path, "out_path") }?;
        out_path.write_path(&unsafe { store_ref(store) }?.base_path)
    })
}

/// Frees a store handle. Null is allowed and does nothing. Nothing on disk is touched.
///
/// # Arguments
/// * `store` - the handle to free
///
/// # Safety
/// `store` must be null or a handle this library gave out that has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_store_free(store: *mut KpmStore) {
    if !store.is_null() {
        drop(unsafe { Box::from_raw(store) });
    }
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_OK};
    use crate::test_utils::{c, last_error, take_string};

    #[test]
    fn test_store_at_holds_the_directory_it_was_given() {
        let mut store = null_mut();
        let mut path = null_mut();

        assert_eq!(
            unsafe { kpm_store_at(c("/tmp/somewhere").as_ptr(), &mut store) },
            KPM_OK
        );
        assert_eq!(unsafe { kpm_store_path(store, &mut path) }, KPM_OK);

        assert_eq!(take_string(path), "/tmp/somewhere");
        unsafe { kpm_store_free(store) };
        unsafe { kpm_store_free(null_mut()) };
    }

    #[test]
    fn test_a_null_store_is_an_invalid_argument() {
        let mut path = null_mut();

        let status = unsafe { kpm_store_path(std::ptr::null(), &mut path) };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`store` is null");
        assert!(path.is_null());
    }
}
