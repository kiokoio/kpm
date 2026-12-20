//! Creates a profile in the store.
//!
//! A profile is written to `profiles/<provider>/<name>/profile.json` under the store's root.
use crate::{
    local_store::{dirs::PackageManagerStore, paths::PathType},
    models::profile::{PROFILE_FILE_NAME, Profile},
};

/// Creates a profile in the store, replacing a profile of the same provider and name.
///
/// # Arguments
/// * `provider` - the profile to store
/// * `name` - the name to store the profile under
pub fn create_profile(provider: Profile, name: &str) -> Result<(), std::io::Error> {
    let store = PackageManagerStore::new()?;
    create_profile_core(store, provider, name)
}

/// Creates a profile in a store given to it, so a test can use a store of its own.
///
/// # Arguments
/// * `store` - the store to write the profile to
/// * `provider` - the profile to store
/// * `name` - the name to store the profile under
pub fn create_profile_core(
    store: PackageManagerStore,
    provider: Profile,
    name: &str,
) -> Result<(), std::io::Error> {
    let profile_path = store.package_path(PathType::Profiles, provider.provider_name(), name)?;
    let data = serde_json::to_vec(&provider).unwrap();
    std::fs::write(profile_path.join(PROFILE_FILE_NAME), data)?;
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::profiles::google_profile;
    use crate::test_utils::store::temp_store;
    use std::fs::remove_dir_all;

    #[test]
    fn test_write() {
        // prep the test
        let name = "test-dev";
        let store = temp_store("create-write");
        let profile = google_profile("kioko-compiler-releases");

        // perform the operation
        create_profile_core(store.clone(), profile.clone(), name)
            .expect("write profile credentials");

        // load the data from the file
        let profile_path = store
            .package_path(PathType::Profiles, profile.provider_name(), name)
            .expect("get base path");
        let buffer =
            std::fs::read_to_string(profile_path.join(PROFILE_FILE_NAME)).expect("read file");
        let loaded_profile: Profile =
            serde_json::from_str(&buffer).expect("deserialize data from file");

        // assert that the written profile is the same as the loaded profile
        assert_eq!(loaded_profile, profile);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
