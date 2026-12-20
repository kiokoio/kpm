//! Lists the profiles in the store.
use crate::{
    local_store::{dirs::PackageManagerStore, paths::PathType},
    models::profile::{PROFILE_FILE_NAME, Provider},
};
use std::io::Error;

/// Lists the names of a provider's profiles, in alphabetical order.
///
/// # Arguments
/// * `provider` - the provider to list the profiles of
pub fn list_profiles(provider: Provider) -> Result<Vec<String>, Error> {
    let store = PackageManagerStore::new()?;
    list_profiles_core(&store, provider)
}

/// Lists the names of a provider's profiles in a store given to it, so a test can use a store
/// of its own.
///
/// A profile is a directory holding a profile file, so the metadata file and anything else in
/// the provider's directory is left out.
///
/// # Arguments
/// * `store` - the store to list the profiles of
/// * `provider` - the provider to list the profiles of
pub fn list_profiles_core(
    store: &PackageManagerStore,
    provider: Provider,
) -> Result<Vec<String>, Error> {
    let provider_dir =
        PathType::Profiles.package_base_path(&store.base_path, provider.dir_name())?;

    let mut names = Vec::new();
    for entry in std::fs::read_dir(provider_dir)? {
        let entry = entry?;
        if !entry.path().join(PROFILE_FILE_NAME).is_file() {
            continue;
        }
        if let Ok(name) = entry.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::remove_dir_all;

    #[test]
    fn test_list_of_an_empty_store_is_empty() {
        let store = store_with_profiles("list-empty", &[], None);

        let names = list_profiles_core(&store, Provider::Google).expect("should list");

        assert!(names.is_empty());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_list_gives_the_names_in_order() {
        let store = store_with_profiles("list-order", &["test", "releases", "another"], None);

        let names = list_profiles_core(&store, Provider::Google).expect("should list");

        assert_eq!(names, vec!["another", "releases", "test"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_list_leaves_out_what_is_not_a_profile() {
        // selecting writes the metadata file beside the profiles
        let store = store_with_profiles("list-not-profiles", &["test"], Some("test"));
        // and a directory with no profile in it
        std::fs::create_dir_all(store.base_path.join("profiles/google/half-made"))
            .expect("should create the directory");

        let names = list_profiles_core(&store, Provider::Google).expect("should list");

        assert_eq!(names, vec!["test"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
