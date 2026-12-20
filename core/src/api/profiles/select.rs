//! Selects the profile a provider uses when no profile is named.
//!
//! The selection is kept in the provider's metadata file, `profiles/<provider>/metadata.json`
//! under the store's root.
use super::get::get_profile_core;
use super::read_meta::{meta_path_core, read_meta_core};
use crate::{local_store::dirs::PackageManagerStore, models::profile::Provider};
use std::io::Error;

/// Selects a profile, so it is the one used for its provider when no profile is named.
///
/// # Arguments
/// * `provider` - the provider the profile belongs to
/// * `name` - the name of the profile to select
pub fn select_profile(provider: Provider, name: &str) -> Result<(), Error> {
    let store = PackageManagerStore::new()?;
    select_profile_core(&store, provider, name)
}

/// Selects a profile in a store given to it, so a test can use a store of its own. The
/// profile has to be there: getting it gives the error when it is not.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider the profile belongs to
/// * `name` - the name of the profile to select
pub fn select_profile_core(
    store: &PackageManagerStore,
    provider: Provider,
    name: &str,
) -> Result<(), Error> {
    get_profile_core(store, provider, Some(name))?;
    write_selection_core(store, provider, Some(name.to_string()))
}

/// Writes what is selected for a provider into its metadata file, keeping the rest of the
/// metadata.
///
/// # Arguments
/// * `store` - the store the metadata is in
/// * `provider` - the provider the selection is for
/// * `selected` - the name of the profile to select, or `None` to select nothing
pub fn write_selection_core(
    store: &PackageManagerStore,
    provider: Provider,
    selected: Option<String>,
) -> Result<(), Error> {
    let mut meta = read_meta_core(store, provider)?;
    meta.selected = selected;
    let data = serde_json::to_vec(&meta)?;
    std::fs::write(meta_path_core(store, provider)?, data)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::remove_dir_all;
    use std::io::ErrorKind;

    #[test]
    fn test_select_writes_the_metadata_file() {
        let store = store_with_profiles("select-writes", &["releases"], None);

        select_profile_core(&store, Provider::Google, "releases").expect("should select");

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");
        assert_eq!(meta.selected, Some("releases".to_string()));
        let meta_path = meta_path_core(&store, Provider::Google).expect("should give the path");
        let written = std::fs::read_to_string(meta_path).expect("should read the file");
        assert_eq!(written, r#"{"selected":"releases"}"#);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_select_replaces_the_selection() {
        let store = store_with_profiles("select-replaces", &["releases", "test"], Some("releases"));

        select_profile_core(&store, Provider::Google, "test").expect("should select again");

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");
        assert_eq!(meta.selected, Some("test".to_string()));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_select_a_missing_profile_is_an_error_and_keeps_the_selection() {
        let store = store_with_profiles("select-missing", &["releases"], Some("releases"));

        let error = select_profile_core(&store, Provider::Google, "nope")
            .expect_err("should not find the profile");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");
        assert_eq!(meta.selected, Some("releases".to_string()));
        assert!(!store.base_path.join("profiles/google/nope").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
