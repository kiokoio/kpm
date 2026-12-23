//! Lists the versions of a binary package in the local store.
use super::list_local::directory_names_core;
use crate::local_store::{
    PathResult,
    dirs::PackageManagerStore,
    paths::{PathType, check_directory_name},
};
use std::io::{Error, ErrorKind};

/// Lists the versions of a package in the local store, in alphabetical order.
///
/// # Arguments
/// * `package` - the name of the package
pub fn list_local_versions(package: &str) -> Result<Vec<String>, Error> {
    let store = PackageManagerStore::new()?;
    list_local_versions_core(&store, package)
}

/// Lists the versions of a package in a store given to it, so a test can use a store of its
/// own. A package that is not in the store is an error.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
pub fn list_local_versions_core(
    store: &PackageManagerStore,
    package: &str,
) -> Result<Vec<String>, Error> {
    list_local_versions_of_type_core(store, PathType::Bins, package)
}

/// Lists the versions of a package of one kind in a store, in alphabetical order. A package
/// that is not in the store is an error.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `path_type` - the kind of package it is
/// * `package` - the name of the package
pub fn list_local_versions_of_type_core(
    store: &PackageManagerStore,
    path_type: PathType,
    package: &str,
) -> Result<Vec<String>, Error> {
    match directory_names_core(&package_dir_core(store, path_type, package)?) {
        Err(error) if error.kind() == ErrorKind::NotFound => Err(Error::new(
            ErrorKind::NotFound,
            format!("there is no local package named `{package}`"),
        )),
        outcome => outcome,
    }
}

/// Gives the directory of a package in the local store without creating it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `path_type` - the kind of package it is
/// * `package` - the name of the package
pub fn package_dir_core(
    store: &PackageManagerStore,
    path_type: PathType,
    package: &str,
) -> PathResult {
    check_directory_name(package)?;
    Ok(store.base_path.join(path_type.dir_name()).join(package))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::bin_packages::store_with_packages;
    use std::fs::remove_dir_all;

    #[test]
    fn test_list_gives_the_versions_of_the_package_in_order() {
        let store = store_with_packages(
            "bin-versions-order",
            &[
                ("kioko-compiler", "v0.1.3"),
                ("kioko-compiler", "v0.1.2"),
                ("other", "v1.0.0"),
            ],
        );

        let versions = list_local_versions_core(&store, "kioko-compiler").expect("should list");

        assert_eq!(versions, vec!["v0.1.2", "v0.1.3"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_list_of_a_missing_package_is_an_error_and_creates_nothing() {
        let store = store_with_packages("bin-versions-missing", &[("kioko-compiler", "v0.1.2")]);

        let error = list_local_versions_core(&store, "nope").expect_err("should not find it");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(error.to_string(), "there is no local package named `nope`");
        assert!(!store.base_path.join("bin/nope").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_list_rejects_a_name_that_leaves_the_store() {
        let store = store_with_packages("bin-versions-rejects", &[("kioko-compiler", "v0.1.2")]);

        let error = list_local_versions_core(&store, "../profiles").expect_err("should reject");

        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
