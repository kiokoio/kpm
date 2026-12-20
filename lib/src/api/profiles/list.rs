//! C interface for listing profiles.
use crate::ffi::errors::guard;
use crate::ffi::provider::provider_from;
use crate::ffi::strings::{KpmStringList, ListOut};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::list::{list_profiles, list_profiles_core};

/// Lists the names of a provider's profiles in the default store, in alphabetical order.
///
/// # Arguments
/// * `provider` - the provider, one of the `KPM_PROVIDER_` values
/// * `out_names` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_profiles(provider: u32, out_names: *mut KpmStringList) -> i32 {
    guard(|| {
        let out_names = unsafe { ListOut::new(out_names, "out_names") }?;
        out_names.write(list_profiles(provider_from(provider)?)?)
    })
}

/// Lists the names of a provider's profiles in a store given to it.
///
/// # Arguments
/// * `store` - the store the profiles are in
/// * `provider` - the provider, one of the `KPM_PROVIDER_` values
/// * `out_names` - where the names are written; free them with `kpm_string_list_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_list_profiles_core(
    store: *const KpmStore,
    provider: u32,
    out_names: *mut KpmStringList,
) -> i32 {
    guard(|| {
        let out_names = unsafe { ListOut::new(out_names, "out_names") }?;
        let store = unsafe { store_ref(store) }?;
        out_names.write(list_profiles_core(store, provider_from(provider)?)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::KPM_OK;
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, empty_list, take_list};

    #[test]
    fn test_list_gives_the_names_in_order() {
        let store = TestStore::new("profile-list");
        for name in ["test", "releases"] {
            unsafe {
                kpm_create_google_profile_core(
                    store.handle,
                    c("p").as_ptr(),
                    c("l").as_ptr(),
                    c("r").as_ptr(),
                    c(name).as_ptr(),
                )
            };
        }
        let mut names = empty_list();

        let status =
            unsafe { kpm_list_profiles_core(store.handle, KPM_PROVIDER_GOOGLE, &mut names) };

        assert_eq!(status, KPM_OK);
        assert_eq!(take_list(&mut names), ["releases", "test"]);
    }

    #[test]
    fn test_list_of_an_empty_store_is_an_empty_list() {
        let store = TestStore::new("profile-list-empty");
        let mut names = empty_list();

        let status =
            unsafe { kpm_list_profiles_core(store.handle, KPM_PROVIDER_GOOGLE, &mut names) };

        assert_eq!(status, KPM_OK);
        assert_eq!(names.len, 0);
        assert!(names.items.is_null());
    }
}
