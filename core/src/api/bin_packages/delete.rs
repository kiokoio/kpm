//! Deletes the directory of a version of a binary package from the local store.
use super::list_versions_local::{list_local_versions_of_type_core, package_dir_core};
use crate::local_store::{
    dirs::PackageManagerStore,
    paths::{PathType, check_directory_name},
};
use std::io::{Error, ErrorKind};

/// Deletes a version of a package from the local store. When it was the package's last
/// version, the package's directory goes with it.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to delete
pub fn delete_package(package: &str, version: &str) -> Result<(), Error> {
    let store = PackageManagerStore::new()?;
    delete_package_core(&store, package, version)
}

/// Deletes a version of a package from a store given to it, so a test can use a store of its
/// own. The version has to be there: listing the package's versions gives the error when the
/// package is not.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to delete
pub fn delete_package_core(
    store: &PackageManagerStore,
    package: &str,
    version: &str,
) -> Result<(), Error> {
    delete_package_of_type_core(store, PathType::Bins, package, version)
}

/// Deletes a version of a package of one kind from a store. The version has to be there. When
/// it was the package's last version, the package's directory goes with it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `path_type` - the kind of package it is
/// * `package` - the name of the package
/// * `version` - the version to delete
pub fn delete_package_of_type_core(
    store: &PackageManagerStore,
    path_type: PathType,
    package: &str,
    version: &str,
) -> Result<(), Error> {
    check_directory_name(version)?;
    let versions = list_local_versions_of_type_core(store, path_type, package)?;
    if !versions.iter().any(|local| local == version) {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("the local package `{package}` has no version `{version}`"),
        ));
    }
    let package_dir = package_dir_core(store, path_type, package)?;
    std::fs::remove_dir_all(package_dir.join(version))?;

    // a package with no versions left would still be listed, so it goes too. This only removes
    // an empty directory: anything else put in there keeps it.
    if versions.len() == 1 {
        let _ = std::fs::remove_dir(&package_dir);
    }
    Ok(())
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::list_local::list_local_packages_core;
    use crate::api::bin_packages::list_versions_local::list_local_versions_core;
    use crate::test_utils::bin_packages::store_with_packages;
    use std::fs::remove_dir_all;

    #[test]
    fn test_delete_removes_the_version_and_keeps_the_others() {
        let store = store_with_packages(
            "bin-delete-version",
            &[("kioko-compiler", "v0.1.2"), ("kioko-compiler", "v0.1.3")],
        );

        delete_package_core(&store, "kioko-compiler", "v0.1.2").expect("should delete");

        let versions = list_local_versions_core(&store, "kioko-compiler").expect("should list");
        assert_eq!(versions, vec!["v0.1.3"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_the_last_version_removes_the_package() {
        let store = store_with_packages(
            "bin-delete-last",
            &[("kioko-compiler", "v0.1.2"), ("other", "v1.0.0")],
        );

        delete_package_core(&store, "kioko-compiler", "v0.1.2").expect("should delete");

        let packages = list_local_packages_core(&store).expect("should list");
        assert_eq!(packages, vec!["other"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_a_missing_version_is_an_error() {
        let store = store_with_packages("bin-delete-no-version", &[("kioko-compiler", "v0.1.2")]);

        let error = delete_package_core(&store, "kioko-compiler", "v9.9.9")
            .expect_err("should not find the version");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(
            error.to_string(),
            "the local package `kioko-compiler` has no version `v9.9.9`"
        );
        assert!(store.base_path.join("bin/kioko-compiler/v0.1.2").is_dir());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_from_a_missing_package_is_an_error() {
        let store = store_with_packages("bin-delete-no-package", &[("kioko-compiler", "v0.1.2")]);

        let error =
            delete_package_core(&store, "nope", "v0.1.2").expect_err("should not find the package");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(error.to_string(), "there is no local package named `nope`");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_delete_rejects_names_that_leave_the_store() {
        let store = store_with_packages("bin-delete-rejects", &[("kioko-compiler", "v0.1.2")]);
        std::fs::create_dir_all(store.base_path.join("profiles/google")).expect("should create");

        for (package, version) in [("../profiles", "google"), ("kioko-compiler", "..")] {
            let error =
                delete_package_core(&store, package, version).expect_err("should reject the name");
            assert_eq!(error.kind(), ErrorKind::InvalidInput, "{package} {version}");
        }
        assert!(store.base_path.join("profiles/google").is_dir());
        assert!(store.base_path.join("bin/kioko-compiler/v0.1.2").is_dir());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
