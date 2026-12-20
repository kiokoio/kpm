//! Reads the metadata of a provider's profiles.
//!
//! The metadata is kept in `profiles/<provider>/metadata.json` under the store's root.
use crate::{
    local_store::{PathResult, dirs::PackageManagerStore, paths::PathType},
    models::profile::{PROFILE_META_FILE_NAME, ProfileMeta, Provider},
};
use std::io::{Error, ErrorKind};

/// Reads the metadata of a provider's profiles. A provider with no metadata yet has nothing
/// selected.
///
/// # Arguments
/// * `provider` - the provider to read the metadata of
pub fn read_meta(provider: Provider) -> Result<ProfileMeta, Error> {
    let store = PackageManagerStore::new()?;
    read_meta_core(&store, provider)
}

/// Reads the metadata of a provider's profiles from a store given to it, so a test can use a
/// store of its own.
///
/// # Arguments
/// * `store` - the store the metadata is in
/// * `provider` - the provider to read the metadata of
pub fn read_meta_core(
    store: &PackageManagerStore,
    provider: Provider,
) -> Result<ProfileMeta, Error> {
    match std::fs::read(meta_path_core(store, provider)?) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(ProfileMeta::default()),
        Err(error) => Err(error),
    }
}

/// Gives the path of a provider's metadata file, creating the provider's directory when it is
/// not there. The file itself is not created.
///
/// # Arguments
/// * `store` - the store the metadata is in
/// * `provider` - the provider the metadata is for
pub fn meta_path_core(store: &PackageManagerStore, provider: Provider) -> PathResult {
    let provider_dir =
        PathType::Profiles.package_base_path(&store.base_path, provider.dir_name())?;
    Ok(provider_dir.join(PROFILE_META_FILE_NAME))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::store::temp_store;
    use std::fs::remove_dir_all;

    /// A store whose Google metadata file holds the contents given, or has no metadata file.
    fn setup(test_name: &str, contents: Option<&str>) -> PackageManagerStore {
        let store = temp_store(test_name);
        if let Some(contents) = contents {
            let meta_path = meta_path_core(&store, Provider::Google).expect("should give the path");
            std::fs::write(meta_path, contents).expect("should write");
        }
        store
    }

    #[test]
    fn test_meta_path_is_in_the_providers_directory() {
        let store = setup("read-meta-path", None);

        let meta_path = meta_path_core(&store, Provider::Google).expect("should give the path");

        assert_eq!(
            meta_path,
            store.base_path.join("profiles/google/metadata.json")
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_read_meta_without_a_file_has_nothing_selected() {
        let store = setup("read-meta-none", None);

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");

        assert_eq!(meta, ProfileMeta::default());
        assert_eq!(meta.selected, None);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_read_meta_reads_the_file() {
        let store = setup("read-meta-file", Some(r#"{"selected":"releases"}"#));

        let meta = read_meta_core(&store, Provider::Google).expect("should read the metadata");

        assert_eq!(meta.selected, Some("releases".to_string()));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_read_meta_of_an_unparsable_file_is_an_error() {
        let store = setup("read-meta-unparsable", Some("not json"));

        let outcome = read_meta_core(&store, Provider::Google);

        assert!(outcome.is_err());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
