//! Gives the path of a file of a bundle in the local store.
//!
//! The file is looked up in the `manifest.json` of the bundle, which is at the top of
//! `bundle/<package>/<version>` under the store's root.
use crate::{
    api::bin_packages::yield_path::version_dir_of_type_core,
    local_store::{PathResult, dirs::PackageManagerStore, paths::PathType},
    models::{bundle::BundleManifest, error::RegistryError},
};
use std::io::{Error, ErrorKind};

/// Gives the full path of a file of a bundle in the local store.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to look in, or `None` for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
pub fn yield_path(package: &str, version: Option<&str>, file_name: &str) -> PathResult {
    let store = PackageManagerStore::new()?;
    yield_path_core(&store, package, version, file_name)
}

/// Gives the full path of a file of a bundle in a store given to it, so a test can use a store
/// of its own. A path in the manifest is matched before a name, and a name that more than one
/// file has is an error giving the paths to choose from.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to look in, or `None` for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
pub fn yield_path_core(
    store: &PackageManagerStore,
    package: &str,
    version: Option<&str>,
    file_name: &str,
) -> PathResult {
    let version_dir = version_dir_of_type_core(store, PathType::Bundles, package, version)?;
    let files = BundleManifest::read(&version_dir)
        .map_err(|error| Error::new(ErrorKind::InvalidData, RegistryError::from(error)))?
        .files;

    if let Some(file) = files.iter().find(|file| file.path == file_name) {
        return Ok(version_dir.join(&file.path));
    }
    let paths: Vec<&str> = files
        .iter()
        .filter(|file| file.name == file_name)
        .map(|file| file.path.as_str())
        .collect();
    match paths.as_slice() {
        [path] => Ok(version_dir.join(path)),
        [] => Err(Error::new(
            ErrorKind::NotFound,
            format!("the local bundle `{package}` has no file `{file_name}`"),
        )),
        paths => Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the local bundle `{package}` has more than one file `{file_name}`, ask for one \
                 by its path: {}",
                paths.join(", ")
            ),
        )),
    }
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::bundles::store_with_bundles;
    use std::fs::{read_to_string, remove_dir_all, remove_file};

    #[test]
    fn test_yield_finds_a_file_by_its_name_or_its_path() {
        let store = store_with_bundles("bundle-yield", &[("cad-templates", "v0.1.2")]);
        let version_dir = store.base_path.join("bundle/cad-templates/v0.1.2");

        for (file_name, path) in [
            ("wing.cad", "wing/wing.cad"),
            ("wing/wing.cad", "wing/wing.cad"),
            ("tail/mod.cad", "tail/mod.cad"),
        ] {
            let found = yield_path_core(&store, "cad-templates", Some("v0.1.2"), file_name)
                .expect("should yield");
            assert_eq!(found, version_dir.join(path), "{file_name}");
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_without_a_version_looks_in_the_latest() {
        let store = store_with_bundles(
            "bundle-yield-latest",
            &[("cad-templates", "v0.9.0"), ("cad-templates", "v0.10.0")],
        );

        let path =
            yield_path_core(&store, "cad-templates", None, "wing.cad").expect("should yield");

        assert_eq!(read_to_string(path).expect("should read"), "v0.10.0");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_a_name_two_files_have_gives_their_paths() {
        let store = store_with_bundles("bundle-yield-twice", &[("cad-templates", "v0.1.2")]);

        let error = yield_path_core(&store, "cad-templates", None, "mod.cad")
            .expect_err("should not choose between them");

        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert_eq!(
            error.to_string(),
            "the local bundle `cad-templates` has more than one file `mod.cad`, ask for one by \
             its path: wing/mod.cad, tail/mod.cad"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_what_is_not_there_is_an_error() {
        let store = store_with_bundles("bundle-yield-missing", &[("cad-templates", "v0.1.2")]);

        for (package, version, file_name) in [
            ("nope", None, "wing.cad"),
            ("cad-templates", Some("v9.9.9"), "wing.cad"),
            ("cad-templates", None, "nope.cad"),
            // the manifest does not list itself
            ("cad-templates", None, "manifest.json"),
        ] {
            let error = yield_path_core(&store, package, version, file_name)
                .expect_err("should not find it");
            assert_eq!(error.kind(), ErrorKind::NotFound, "{package} {file_name}");
        }

        remove_file(
            store
                .base_path
                .join("bundle/cad-templates/v0.1.2/manifest.json"),
        )
        .expect("should remove");
        let error = yield_path_core(&store, "cad-templates", None, "wing.cad")
            .expect_err("should have no manifest");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
