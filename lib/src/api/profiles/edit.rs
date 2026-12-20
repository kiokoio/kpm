//! C interface for replacing what a profile points at.
use crate::ffi::errors::guard;
use crate::ffi::provider::google_profile_from;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::edit::{edit_profile, edit_profile_core};
use std::ffi::c_char;

/// Replaces what an existing Google profile in the default store points at.
///
/// # Arguments
/// * `project` - the Google Cloud project the repository is in
/// * `location` - the location of the repository
/// * `repository` - the name of the repository
/// * `name` - the name of the profile, which has to exist
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_edit_google_profile(
    project: *const c_char,
    location: *const c_char,
    repository: *const c_char,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let profile = unsafe { google_profile_from(project, location, repository) }?;
        Ok(edit_profile(profile, unsafe {
            required_str(name, "name")
        }?)?)
    })
}

/// Replaces what an existing Google profile points at, in a store given to it.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `project` - the Google Cloud project the repository is in
/// * `location` - the location of the repository
/// * `repository` - the name of the repository
/// * `name` - the name of the profile, which has to exist
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_edit_google_profile_core(
    store: *const KpmStore,
    project: *const c_char,
    location: *const c_char,
    repository: *const c_char,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let store = unsafe { store_ref(store) }?;
        let profile = unsafe { google_profile_from(project, location, repository) }?;
        Ok(edit_profile_core(store, profile, unsafe {
            required_str(name, "name")
        }?)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, c, last_error};

    #[test]
    fn test_edit_replaces_an_existing_profile() {
        let store = TestStore::new("profile-edit");
        let (project, location, name) = (c("something-123456"), c("europe-west2"), c("releases"));
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                project.as_ptr(),
                location.as_ptr(),
                c("old").as_ptr(),
                name.as_ptr(),
            )
        };

        let status = unsafe {
            kpm_edit_google_profile_core(
                store.handle,
                project.as_ptr(),
                location.as_ptr(),
                c("new").as_ptr(),
                name.as_ptr(),
            )
        };

        assert_eq!(status, KPM_OK);
        let written =
            std::fs::read_to_string(store.path.join("profiles/google/releases/profile.json"))
                .expect("should read");
        assert!(
            written.contains("new") && !written.contains("old"),
            "{written}"
        );
    }

    #[test]
    fn test_edit_of_a_profile_that_is_not_there_is_not_found() {
        let store = TestStore::new("profile-edit-missing");

        let status = unsafe {
            kpm_edit_google_profile_core(
                store.handle,
                c("p").as_ptr(),
                c("l").as_ptr(),
                c("r").as_ptr(),
                c("releases").as_ptr(),
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(last_error(), "there is no google profile named `releases`");
    }
}
