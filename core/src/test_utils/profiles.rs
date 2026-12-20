//! Profiles for tests.
use super::store::temp_store;
use crate::api::profiles::create::create_profile_core;
use crate::api::profiles::select::select_profile_core;
use crate::local_store::dirs::PackageManagerStore;
use crate::models::profile::{Profile, Provider};

/// Gives a Google profile for a repository, so two profiles in a test can be told apart.
///
/// # Arguments
/// * `repository` - the repository the profile points at
///
/// # Returns
/// The profile.
pub fn google_profile(repository: &str) -> Profile {
    Profile::new_google("something-123456", "europe-west2", repository)
}

/// Gives a store on its own temporary directory holding a Google profile for each name given,
/// each pointing at a repository of the same name, with one of them selected when asked for.
///
/// # Arguments
/// * `test_name` - a name no other test uses
/// * `profiles` - the names of the profiles to create
/// * `selected` - the name of the profile to select, or `None` to select nothing
///
/// # Returns
/// The store.
pub fn store_with_profiles(
    test_name: &str,
    profiles: &[&str],
    selected: Option<&str>,
) -> PackageManagerStore {
    let store = temp_store(test_name);
    for name in profiles {
        create_profile_core(store.clone(), google_profile(name), name).expect("should create");
    }
    if let Some(selected) = selected {
        select_profile_core(&store, Provider::Google, selected).expect("should select");
    }
    store
}
