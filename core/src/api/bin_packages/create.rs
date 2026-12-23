//! Creates the directory of a version of a binary package in the local store.
//!
//! The directory is `bin/<package>/<version>` under the store's root.
use crate::local_store::{PathResult, dirs::PackageManagerStore, paths::PathType};

/// Creates the directory of a version of a package, or leaves it as it is when it is already
/// there.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version of the package
pub fn create_package(package: &str, version: &str) -> PathResult {
    let store = PackageManagerStore::new()?;
    create_package_core(&store, package, version)
}

/// Creates the directory of a version of a package in a store given to it, so a test can use
/// a store of its own.
///
/// # Arguments
/// * `store` - the store to create the directory in
/// * `package` - the name of the package
/// * `version` - the version of the package
pub fn create_package_core(
    store: &PackageManagerStore,
    package: &str,
    version: &str,
) -> PathResult {
    create_package_of_type_core(store, PathType::Bins, package, version)
}

/// Creates the directory of a version of a package of one kind in a store.
///
/// # Arguments
/// * `store` - the store to create the directory in
/// * `path_type` - the kind of package it is
/// * `package` - the name of the package
/// * `version` - the version of the package
pub fn create_package_of_type_core(
    store: &PackageManagerStore,
    path_type: PathType,
    package: &str,
    version: &str,
) -> PathResult {
    store.package_path(path_type, package, version)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::store::temp_store;
    use std::fs::remove_dir_all;
    use std::io::ErrorKind;

    #[test]
    fn test_create_makes_the_version_directory() {
        let store = temp_store("bin-create");

        let path = create_package_core(&store, "kioko-compiler", "v0.1.2").expect("should create");

        assert_eq!(path, store.base_path.join("bin/kioko-compiler/v0.1.2"));
        assert!(path.is_dir());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_create_twice_keeps_what_is_in_the_directory() {
        let store = temp_store("bin-create-twice");
        let path = create_package_core(&store, "kioko-compiler", "v0.1.2").expect("should create");
        std::fs::write(path.join("kioko-compiler"), "binary").expect("should write");

        let again = create_package_core(&store, "kioko-compiler", "v0.1.2").expect("should create");

        assert_eq!(again, path);
        assert!(path.join("kioko-compiler").is_file());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_create_rejects_names_that_leave_the_store() {
        let store = temp_store("bin-create-rejects");

        for (package, version) in [("..", "v0.1.2"), ("kioko-compiler", "../up"), ("a/b", "v1")] {
            let error =
                create_package_core(&store, package, version).expect_err("should reject the name");
            assert_eq!(error.kind(), ErrorKind::InvalidInput, "{package} {version}");
        }
        assert!(!store.base_path.exists());
    }
}
