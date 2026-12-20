//! Deletes a profile from the store.
use super::get::get_profile_core;
use super::read_meta::read_meta_core;
use super::select::write_selection_core;
use crate::{
    local_store::{dirs::PackageManagerStore, paths::PathType},
    models::profile::Provider,
};
use std::io::Error;

/// Deletes a profile from the store. When the profile was the selected one for its provider,
/// nothing is selected afterwards.
///
/// # Arguments
/// * `provider` - the provider the profile belongs to
/// * `name` - the name of the profile to delete
pub fn delete_profile(provider: Provider, name: &str) -> Result<(), Error> {
    let store = PackageManagerStore::new()?;
    delete_profile_core(&store, provider, name)
}

/// Deletes a profile from a store given to it, so a test can use a store of its own. The
/// profile has to be there: getting it gives the error when it is not.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider the profile belongs to
/// * `name` - the name of the profile to delete
pub fn delete_profile_core(
    store: &PackageManagerStore,
    provider: Provider,
    name: &str,
) -> Result<(), Error> {
    get_profile_core(store, provider, Some(name))?;
    let profile_dir =
        PathType::Profiles.package_path(&store.base_path, provider.dir_name(), name)?;
    std::fs::remove_dir_all(profile_dir)?;

    // a selection must never name a profile that is gone
    if read_meta_core(store, provider)?.selected.as_deref() == Some(name) {
        write_selection_core(store, provider, None)?;
    }
    Ok(())
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::profiles::{google_profile, store_with_profiles};
    use std::fs::remove_dir_all;
    use std::io::ErrorKind;

    #[test]
    fn test_delete_removes_the_profile() {
        let store = store_with_profiles("delete-removes", &["releases", "test"], None);

        delete_profile_core(&store, Provider::Google, "releases").expect("should delete");

        assert!(!store.base_path.join("profiles/google/releases").exists());
        let kept = get_profile_core(&store, Provider::Google, Some("test"))
            .expect("should still have the other profile");
        assert_eq!(kept, google_profile("test"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_the_selected_profile_clears_the_selection() {
        let store = store_with_profiles("delete-selected", &["releases"], Some("releases"));

        delete_profile_core(&store, Provider::Google, "releases").expect("should delete");

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");
        assert_eq!(meta.selected, None);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_another_profile_keeps_the_selection() {
        let store = store_with_profiles("delete-other", &["releases", "test"], Some("releases"));

        delete_profile_core(&store, Provider::Google, "test").expect("should delete");

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");
        assert_eq!(meta.selected, Some("releases".to_string()));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_a_missing_profile_is_an_error() {
        let store = store_with_profiles("delete-missing", &["releases"], None);

        let error = delete_profile_core(&store, Provider::Google, "nope")
            .expect_err("should not find the profile");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert!(store.base_path.join("profiles/google/releases").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
