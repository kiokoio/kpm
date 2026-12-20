//! Gets a profile from the store.
//!
//! A profile is asked for by name, or without one to get the profile selected for its
//! provider.
use super::read_meta::read_meta_core;
use crate::{
    local_store::{dirs::PackageManagerStore, paths::PathType},
    models::profile::{PROFILE_FILE_NAME, Profile, Provider},
};
use std::io::{Error, ErrorKind};

/// Gets a Google profile from the store.
///
/// # Arguments
/// * `name` - the name of the profile, or `None` for the selected Google profile
pub fn get_google_profile(name: Option<&str>) -> Result<Profile, Error> {
    let store = PackageManagerStore::new()?;
    get_profile_core(&store, Provider::Google, name)
}

/// Gets a profile of a provider from a store given to it, so a test can use a store of its
/// own. Nothing is created for a profile that is not there.
///
/// # Arguments
/// * `store` - the store to read the profile from
/// * `provider` - the provider the profile belongs to
/// * `name` - the name of the profile, or `None` for the provider's selected profile
pub fn get_profile_core(
    store: &PackageManagerStore,
    provider: Provider,
    name: Option<&str>,
) -> Result<Profile, Error> {
    let name = match name {
        Some(name) => name.to_string(),
        None => read_meta_core(store, provider)?.selected.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                format!("no {} profile is selected", provider.dir_name()),
            )
        })?,
    };

    // the path type is used directly: the store's own function would create the directory
    let file_path = PathType::Profiles
        .package_path(&store.base_path, provider.dir_name(), &name)?
        .join(PROFILE_FILE_NAME);
    let data = match std::fs::read(&file_path) {
        Ok(data) => data,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("there is no {} profile named `{name}`", provider.dir_name()),
            ));
        }
        Err(error) => return Err(error),
    };
    let profile: Profile = serde_json::from_slice(&data)?;
    if profile.provider() != provider {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!(
                "the {} profile `{name}` holds a {} profile",
                provider.dir_name(),
                profile.provider().dir_name()
            ),
        ));
    }
    Ok(profile)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::profiles::{google_profile, store_with_profiles};
    use std::fs::remove_dir_all;

    #[test]
    fn test_get_by_name() {
        let store = store_with_profiles("get-by-name", &["releases"], None);

        let loaded = get_profile_core(&store, Provider::Google, Some("releases"))
            .expect("should get the profile");

        assert_eq!(loaded, google_profile("releases"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_get_without_a_name_gives_the_selected_profile() {
        let store = store_with_profiles("get-selected", &["releases", "test"], Some("test"));

        let loaded =
            get_profile_core(&store, Provider::Google, None).expect("should get the profile");

        assert_eq!(loaded, google_profile("test"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_get_by_name_wins_over_the_selected_profile() {
        let store = store_with_profiles("get-name-wins", &["releases", "test"], Some("test"));

        let loaded = get_profile_core(&store, Provider::Google, Some("releases"))
            .expect("should get the profile");

        assert_eq!(loaded, google_profile("releases"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_get_without_a_name_or_a_selection_is_an_error() {
        let store = store_with_profiles("get-nothing-selected", &["releases"], None);

        let error = get_profile_core(&store, Provider::Google, None)
            .expect_err("should have nothing to give");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(error.to_string(), "no google profile is selected");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_get_a_missing_profile_is_an_error_and_creates_nothing() {
        let store = store_with_profiles("get-missing", &["releases"], None);

        let error = get_profile_core(&store, Provider::Google, Some("nope"))
            .expect_err("should not find the profile");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(error.to_string(), "there is no google profile named `nope`");
        assert!(!store.base_path.join("profiles/google/nope").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
