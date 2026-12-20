//! C interface for reading a profile.
use crate::ffi::errors::{FfiError, guard};
use crate::ffi::strings::{StringOut, optional_str, to_c_string};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::get::{get_google_profile, get_profile_core};
use kpm_core::models::profile::{Profile, Provider};
use std::ffi::c_char;

/// Reads a Google profile from the default store.
///
/// # Arguments
/// * `name` - the name of the profile, or null for the selected profile
/// * `out_project` - where the project is written; free it with `kpm_string_free`
/// * `out_location` - where the location is written; free it with `kpm_string_free`
/// * `out_repository` - where the repository is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_get_google_profile(
    name: *const c_char,
    out_project: *mut *mut c_char,
    out_location: *mut *mut c_char,
    out_repository: *mut *mut c_char,
) -> i32 {
    guard(|| unsafe {
        give_google_profile(out_project, out_location, out_repository, || {
            Ok(get_google_profile(optional_str(name, "name")?)?)
        })
    })
}

/// Reads a Google profile from a store given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `name` - the name of the profile, or null for the selected profile
/// * `out_project` - where the project is written; free it with `kpm_string_free`
/// * `out_location` - where the location is written; free it with `kpm_string_free`
/// * `out_repository` - where the repository is written; free it with `kpm_string_free`
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_get_google_profile_core(
    store: *const KpmStore,
    name: *const c_char,
    out_project: *mut *mut c_char,
    out_location: *mut *mut c_char,
    out_repository: *mut *mut c_char,
) -> i32 {
    guard(|| unsafe {
        give_google_profile(out_project, out_location, out_repository, || {
            let name = optional_str(name, "name")?;
            Ok(get_profile_core(store_ref(store)?, Provider::Google, name)?)
        })
    })
}

/// Empties the three places C gave, reads the profile, and writes its fields to them. All
/// three are copied before any is handed over, so an error leaves all three null.
///
/// # Safety
/// Each place must be null or point at a `char *` that can be written until the call returns.
unsafe fn give_google_profile(
    out_project: *mut *mut c_char,
    out_location: *mut *mut c_char,
    out_repository: *mut *mut c_char,
    profile: impl FnOnce() -> Result<Profile, FfiError>,
) -> Result<(), FfiError> {
    let out_project = unsafe { StringOut::new(out_project, "out_project") }?;
    let out_location = unsafe { StringOut::new(out_location, "out_location") }?;
    let out_repository = unsafe { StringOut::new(out_repository, "out_repository") }?;
    match profile()? {
        Profile::Google {
            project,
            location,
            repository,
        } => {
            let project = to_c_string(&project)?;
            let location = to_c_string(&location)?;
            let repository = to_c_string(&repository)?;
            out_project.set(project);
            out_location.set(location);
            out_repository.set(repository);
        }
    }
    Ok(())
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::api::profiles::select::kpm_select_profile_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{TestStore, c, last_error, take_string};
    use std::ptr::null_mut;

    /// A store holding the profile `releases`, selected or not.
    fn setup(test_name: &str, selected: bool) -> TestStore {
        let store = TestStore::new(test_name);
        let name = c("releases");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                name.as_ptr(),
            );
            if selected {
                kpm_select_profile_core(store.handle, KPM_PROVIDER_GOOGLE, name.as_ptr());
            }
        }
        store
    }

    #[test]
    fn test_get_by_name_gives_the_three_fields() {
        let store = setup("profile-get", false);
        let (mut project, mut location, mut repository) = (null_mut(), null_mut(), null_mut());

        let status = unsafe {
            kpm_get_google_profile_core(
                store.handle,
                c("releases").as_ptr(),
                &mut project,
                &mut location,
                &mut repository,
            )
        };

        assert_eq!(status, KPM_OK);
        assert_eq!(take_string(project), "something-123456");
        assert_eq!(take_string(location), "europe-west2");
        assert_eq!(take_string(repository), "test");
    }

    #[test]
    fn test_get_with_a_null_name_gives_the_selected_profile() {
        let store = setup("profile-get-selected", true);
        let (mut project, mut location, mut repository) = (null_mut(), null_mut(), null_mut());

        let status = unsafe {
            kpm_get_google_profile_core(
                store.handle,
                std::ptr::null(),
                &mut project,
                &mut location,
                &mut repository,
            )
        };

        assert_eq!(status, KPM_OK);
        assert_eq!(take_string(project), "something-123456");
        take_string(location);
        take_string(repository);
    }

    #[test]
    fn test_get_with_nothing_selected_is_not_found_and_gives_nothing() {
        let store = setup("profile-get-none", false);
        let (mut project, mut location, mut repository) = (null_mut(), null_mut(), null_mut());

        let status = unsafe {
            kpm_get_google_profile_core(
                store.handle,
                std::ptr::null(),
                &mut project,
                &mut location,
                &mut repository,
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(last_error(), "no google profile is selected");
        assert!(project.is_null() && location.is_null() && repository.is_null());
    }
}
