//! C interface for selecting the profile used when none is named.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::select::{select_profile, select_profile_core};
use std::ffi::c_char;

/// Selects the profile of the default store that is used when none is named. The profile has
/// to exist.
///
/// # Arguments
/// * `provider` - the provider the profile belongs to, one of the `KPM_PROVIDER_` values
/// * `name` - the name of the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_select_profile(provider: u32, name: *const c_char) -> i32 {
    guard(|| {
        let name = unsafe { required_str(name, "name") }?;
        Ok(select_profile(provider_from(provider)?, name)?)
    })
}

/// Selects the profile used when none is named, in a store given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider the profile belongs to, one of the `KPM_PROVIDER_` values
/// * `name` - the name of the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_select_profile_core(
    store: *const KpmStore,
    provider: u32,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let store = unsafe { store_ref(store) }?;
        let name = unsafe { required_str(name, "name") }?;
        Ok(select_profile_core(store, provider_from(provider)?, name)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c};

    #[test]
    fn test_select_records_the_profile() {
        let store = TestStore::new("profile-select");
        let name = c("releases");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("p").as_ptr(),
                c("l").as_ptr(),
                c("r").as_ptr(),
                name.as_ptr(),
            )
        };

        let status =
            unsafe { kpm_select_profile_core(store.handle, KPM_PROVIDER_GOOGLE, name.as_ptr()) };

        assert_eq!(status, KPM_OK);
        let meta = std::fs::read_to_string(store.path.join("profiles/google/metadata.json"))
            .expect("should read");
        assert!(meta.contains("releases"), "{meta}");
    }

    #[test]
    fn test_select_of_a_profile_that_is_not_there_is_not_found() {
        let store = TestStore::new("profile-select-missing");

        let status = unsafe {
            kpm_select_profile_core(store.handle, KPM_PROVIDER_GOOGLE, c("releases").as_ptr())
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
    }
}
