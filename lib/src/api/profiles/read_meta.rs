//! C interface for reading what is remembered about a provider's profiles.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::StringOut;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::read_meta::{read_meta, read_meta_core};
use std::ffi::c_char;

/// Reads which of a provider's profiles is selected in the default store.
///
/// # Arguments
/// * `provider` - the provider, one of the `KPM_PROVIDER_` values
/// * `out_selected` - where the name of the selected profile is written, or null when none
///   is selected; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_read_meta(provider: u32, out_selected: *mut *mut c_char) -> i32 {
    guard(|| {
        let out_selected = unsafe { StringOut::new(out_selected, "out_selected") }?;
        match read_meta(provider_from(provider)?)?.selected {
            Some(selected) => out_selected.write(&selected),
            None => Ok(()),
        }
    })
}

/// Reads which of a provider's profiles is selected in a store given to it.
///
/// # Arguments
/// * `store` - the store the profiles are in
/// * `provider` - the provider, one of the `KPM_PROVIDER_` values
/// * `out_selected` - where the name of the selected profile is written, or null when none
///   is selected; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_read_meta_core(
    store: *const KpmStore,
    provider: u32,
    out_selected: *mut *mut c_char,
) -> i32 {
    guard(|| {
        let out_selected = unsafe { StringOut::new(out_selected, "out_selected") }?;
        let store = unsafe { store_ref(store) }?;
        match read_meta_core(store, provider_from(provider)?)?.selected {
            Some(selected) => out_selected.write(&selected),
            None => Ok(()),
        }
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::api::profiles::select::kpm_select_profile_core;
    use crate::ffi::errors::KPM_OK;
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, take_string};
    use std::ptr::null_mut;

    #[test]
    fn test_read_meta_gives_null_when_nothing_is_selected() {
        let store = TestStore::new("profile-meta-none");
        let mut selected = c("stale").into_raw();
        let stale = selected;

        let status =
            unsafe { kpm_read_meta_core(store.handle, KPM_PROVIDER_GOOGLE, &mut selected) };

        assert_eq!(status, KPM_OK);
        assert!(selected.is_null());
        take_string(stale);
    }

    #[test]
    fn test_read_meta_gives_the_selected_profile() {
        let store = TestStore::new("profile-meta");
        let name = c("releases");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("p").as_ptr(),
                c("l").as_ptr(),
                c("r").as_ptr(),
                name.as_ptr(),
            );
            kpm_select_profile_core(store.handle, KPM_PROVIDER_GOOGLE, name.as_ptr());
        }
        let mut selected = null_mut();

        let status =
            unsafe { kpm_read_meta_core(store.handle, KPM_PROVIDER_GOOGLE, &mut selected) };

        assert_eq!(status, KPM_OK);
        assert_eq!(take_string(selected), "releases");
    }
}
