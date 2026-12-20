//! C interface for creating a profile.
use crate::ffi::errors::guard;
use crate::ffi::provider::google_profile_from;
use crate::ffi::strings::required_str;
use crate::store::{KpmStore, store_ref};
use kpm_core::api::profiles::create::{create_profile, create_profile_core};
use std::ffi::c_char;

/// Saves a Google profile in the default store, replacing one of the same name.
///
/// # Arguments
/// * `project` - the Google Cloud project the repository is in
/// * `location` - the location of the repository
/// * `repository` - the name of the repository
/// * `name` - the name to give the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_google_profile(
    project: *const c_char,
    location: *const c_char,
    repository: *const c_char,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let profile = unsafe { google_profile_from(project, location, repository) }?;
        Ok(create_profile(profile, unsafe {
            required_str(name, "name")
        }?)?)
    })
}

/// Saves a Google profile in a store given to it.
///
/// # Arguments
/// * `store` - the store to save the profile in
/// * `project` - the Google Cloud project the repository is in
/// * `location` - the location of the repository
/// * `repository` - the name of the repository
/// * `name` - the name to give the profile
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_create_google_profile_core(
    store: *const KpmStore,
    project: *const c_char,
    location: *const c_char,
    repository: *const c_char,
    name: *const c_char,
) -> i32 {
    guard(|| {
        let store = unsafe { store_ref(store) }?;
        let profile = unsafe { google_profile_from(project, location, repository) }?;
        let name = unsafe { required_str(name, "name") }?;
        Ok(create_profile_core(store.clone(), profile, name)?)
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_OK};
    use crate::test_utils::{TestStore, c, last_error};

    #[test]
    fn test_create_writes_the_profile_file() {
        let store = TestStore::new("profile-create");

        let status = unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                c("releases").as_ptr(),
            )
        };

        assert_eq!(status, KPM_OK);
        let written =
            std::fs::read_to_string(store.path.join("profiles/google/releases/profile.json"))
                .expect("should read");
        assert!(written.contains("something-123456"), "{written}");
    }

    #[test]
    fn test_create_with_a_null_string_is_an_invalid_argument() {
        let store = TestStore::new("profile-create-null");

        let status = unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                std::ptr::null(),
                c("test").as_ptr(),
                c("releases").as_ptr(),
            )
        };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`location` is null");
        assert!(!store.path.join("profiles").exists());
    }
}
