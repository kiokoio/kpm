//! C interface for deleting a profile.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::delete::{delete_profile, delete_profile_core};
use std::ffi::c_char;

/// Deletes a profile from the default store. When it is the selected profile, none is selected
/// afterwards.
///
/// # Arguments
/// * `provider` - the provider the profile belongs to, one of the `KPM_PROVIDER_` values
/// * `name` - the name of the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_profile(provider: u32, name: *const c_char) -> i32 {
    guard(|| {
        let name = unsafe { required_str(name, "name") }?;
        Ok(delete_profile(provider_from(provider)?, name)?)
    })
}

/// Deletes a profile from a store given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider the profile belongs to, one of the `KPM_PROVIDER_` values
/// * `name` - the name of the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_delete_profile_core(
    store: *const KpmStore,
    provider: u32,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let store = unsafe { store_ref(store) }?;
        let name = unsafe { required_str(name, "name") }?;
        Ok(delete_profile_core(store, provider_from(provider)?, name)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, last_error};

    #[test]
    fn test_delete_removes_the_profile() {
        let store = TestStore::new("profile-delete");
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
            unsafe { kpm_delete_profile_core(store.handle, KPM_PROVIDER_GOOGLE, name.as_ptr()) };

        assert_eq!(status, KPM_OK);
        assert!(!store.path.join("profiles/google/releases").exists());
    }

    #[test]
    fn test_delete_of_a_profile_that_is_not_there_is_not_found() {
        let store = TestStore::new("profile-delete-missing");

        let status = unsafe {
            kpm_delete_profile_core(store.handle, KPM_PROVIDER_GOOGLE, c("releases").as_ptr())
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
    }

    #[test]
    fn test_delete_with_an_unknown_provider_is_an_invalid_argument() {
        let store = TestStore::new("profile-delete-provider");

        let status = unsafe { kpm_delete_profile_core(store.handle, 41, c("releases").as_ptr()) };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`provider` is 41, which is not a provider");
    }
}
