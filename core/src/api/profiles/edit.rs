//! Edits a profile in the store.
use super::create::create_profile_core;
use super::get::get_profile_core;
use crate::{local_store::dirs::PackageManagerStore, models::profile::Profile};
use std::io::Error;

/// Replaces the contents of a profile that is already in the store. The profile keeps its
/// name, and stays selected when it was.
///
/// # Arguments
/// * `profile` - the new contents of the profile
/// * `name` - the name of the profile to edit
pub fn edit_profile(profile: Profile, name: &str) -> Result<(), Error> {
    let store = PackageManagerStore::new()?;
    edit_profile_core(&store, profile, name)
}

/// Replaces the contents of a profile in a store given to it, so a test can use a store of
/// its own. The profile has to be there: getting it gives the error when it is not, and
/// creating it again overwrites the file.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `profile` - the new contents of the profile
/// * `name` - the name of the profile to edit
pub fn edit_profile_core(
    store: &PackageManagerStore,
    profile: Profile,
    name: &str,
) -> Result<(), Error> {
    get_profile_core(store, profile.provider(), Some(name))?;
    create_profile_core(store.clone(), profile, name)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::models::profile::Provider;
    use crate::test_utils::profiles::{google_profile, store_with_profiles};
    use std::fs::remove_dir_all;
    use std::io::ErrorKind;

    #[test]
    fn test_edit_replaces_the_contents() {
        let store = store_with_profiles("edit-replaces", &["releases"], None);
        let edited = google_profile("edited");

        edit_profile_core(&store, edited.clone(), "releases").expect("should edit");

        let loaded = get_profile_core(&store, Provider::Google, Some("releases"))
            .expect("should get the profile");
        assert_eq!(loaded, edited);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_edit_leaves_other_profiles_alone() {
        let store = store_with_profiles("edit-others", &["releases", "test"], None);

        edit_profile_core(&store, google_profile("edited"), "releases").expect("should edit");

        let loaded = get_profile_core(&store, Provider::Google, Some("test"))
            .expect("should get the profile");
        assert_eq!(loaded, google_profile("test"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_edit_a_missing_profile_is_an_error_and_creates_nothing() {
        let store = store_with_profiles("edit-missing", &["releases"], None);

        let error = edit_profile_core(&store, google_profile("edited"), "nope")
            .expect_err("should not find the profile");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert!(!store.base_path.join("profiles/google/nope").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
