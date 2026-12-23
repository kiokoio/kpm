//! Lists the binary packages in the local store.
use crate::local_store::{dirs::PackageManagerStore, paths::PathType};
use std::io::{Error, ErrorKind};
use std::path::Path;

/// Lists the names of the packages in the local store, in alphabetical order.
pub fn list_local_packages() -> Result<Vec<String>, Error> {
    let store = PackageManagerStore::new()?;
    list_local_packages_core(&store)
}

/// Lists the names of the packages in a store given to it, so a test can use a store of its
/// own. A store with no binaries directory yet has no packages.
///
/// # Arguments
/// * `store` - the store to list the packages of
pub fn list_local_packages_core(store: &PackageManagerStore) -> Result<Vec<String>, Error> {
    list_local_packages_of_type_core(store, PathType::Bins)
}

/// Lists the names of the packages of one kind in a store, in alphabetical order. A store with
/// no directory for that kind yet has no packages of it.
///
/// # Arguments
/// * `store` - the store to list the packages of
/// * `path_type` - the kind of package to list
pub fn list_local_packages_of_type_core(
    store: &PackageManagerStore,
    path_type: PathType,
) -> Result<Vec<String>, Error> {
    match directory_names_core(&store.base_path.join(path_type.dir_name())) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        outcome => outcome,
    }
}

/// Lists the names of the directories inside a directory, in alphabetical order. Files are
/// left out.
///
/// # Arguments
/// * `directory` - the directory to list the directories of
pub fn directory_names_core(directory: &Path) -> Result<Vec<String>, Error> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.path().is_dir() {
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
    use crate::test_utils::bin_packages::store_with_packages;
    use std::fs::remove_dir_all;

    #[test]
    fn test_list_of_an_empty_store_is_empty_and_creates_nothing() {
        let store = store_with_packages("bin-list-empty", &[]);

        let names = list_local_packages_core(&store).expect("should list");

        assert!(names.is_empty());
        assert!(!store.base_path.exists());
    }

    #[test]
    fn test_list_gives_each_package_once_in_order() {
        let store = store_with_packages(
            "bin-list-order",
            &[
                ("other", "v1.0.0"),
                ("kioko-compiler", "v0.1.2"),
                ("kioko-compiler", "v0.1.3"),
            ],
        );

        let names = list_local_packages_core(&store).expect("should list");

        assert_eq!(names, vec!["kioko-compiler", "other"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_list_leaves_out_files() {
        let store = store_with_packages("bin-list-files", &[("kioko-compiler", "v0.1.2")]);
        std::fs::write(store.base_path.join("bin/notes.txt"), "a file").expect("should write");

        let names = list_local_packages_core(&store).expect("should list");

        assert_eq!(names, vec!["kioko-compiler"]);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
