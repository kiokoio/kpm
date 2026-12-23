//! Gives the path of a binary in the local store, so it can be run directly.
//!
//! The binary is the file named after its package (with `.exe` on Windows) inside
//! `bin/<package>/<version>` under the store's root.
use super::list_versions_local::{list_local_versions_of_type_core, package_dir_core};
use crate::{
    local_store::{
        PathResult,
        dirs::PackageManagerStore,
        paths::{PathType, check_directory_name},
    },
    models::version::latest_version,
};
use std::env::consts::EXE_SUFFIX;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

/// Gives the full path of a package's binary in the local store.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to give the binary of, or `None` for the latest local version
pub fn yield_path(package: &str, version: Option<&str>) -> PathResult {
    let store = PackageManagerStore::new()?;
    yield_path_core(&store, package, version)
}

/// Gives the full path of a package's binary in a store given to it, so a test can use a store
/// of its own. The version has to be in the store: listing the package's versions gives the
/// error when the package is not.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to give the binary of, or `None` for the latest local version
pub fn yield_path_core(
    store: &PackageManagerStore,
    package: &str,
    version: Option<&str>,
) -> PathResult {
    let version_dir = version_dir_of_type_core(store, PathType::Bins, package, version)?;
    let binary_name = format!("{package}{EXE_SUFFIX}");
    find_file_core(&version_dir, &binary_name)?.ok_or_else(|| {
        let version = version_dir.file_name().unwrap_or_default().display();
        Error::new(
            ErrorKind::NotFound,
            format!("version `{version}` of the local package `{package}` has no `{binary_name}`"),
        )
    })
}

/// Gives the directory of a version of a package of one kind in a store. The version has to be
/// in the store: listing the package's versions gives the error when the package is not.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `path_type` - the kind of package it is
/// * `package` - the name of the package
/// * `version` - the version to give the directory of, or `None` for the latest local version
pub fn version_dir_of_type_core(
    store: &PackageManagerStore,
    path_type: PathType,
    package: &str,
    version: Option<&str>,
) -> PathResult {
    let versions = list_local_versions_of_type_core(store, path_type, package)?;
    let version = match version {
        Some(version) => {
            check_directory_name(version)?;
            if !versions.iter().any(|local| local == version) {
                return Err(Error::new(
                    ErrorKind::NotFound,
                    format!("the local package `{package}` has no version `{version}`"),
                ));
            }
            version
        }
        None => latest_version(&versions).ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                format!("the local package `{package}` has no versions"),
            )
        })?,
    };
    Ok(package_dir_core(store, path_type, package)?.join(version))
}

/// Looks for a file by name in a directory and the directories inside it. A file directly in a
/// directory is found before one deeper down, and directories are looked through in
/// alphabetical order.
///
/// # Arguments
/// * `directory` - the directory to look in
/// * `file_name` - the name of the file to look for
pub fn find_file_core(directory: &Path, file_name: &str) -> Result<Option<PathBuf>, Error> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        entries.push(entry?.path());
    }
    entries.sort();

    let named = |path: &&PathBuf| path.file_name().is_some_and(|name| name == file_name);
    if let Some(found) = entries.iter().filter(|path| path.is_file()).find(named) {
        return Ok(Some(found.clone()));
    }
    for inner in entries.iter().filter(|path| path.is_dir()) {
        if let Some(found) = find_file_core(inner, file_name)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::bin_packages::{binary_name, store_with_binaries, store_with_packages};
    use std::fs::remove_dir_all;

    #[test]
    fn test_yield_the_path_of_a_version() {
        let store = store_with_binaries(
            "bin-yield-version",
            &[("kioko-compiler", "v0.1.2"), ("kioko-compiler", "v0.1.3")],
        );

        let path = yield_path_core(&store, "kioko-compiler", Some("v0.1.2")).expect("should yield");

        assert_eq!(
            path,
            store
                .base_path
                .join("bin/kioko-compiler/v0.1.2")
                .join(binary_name("kioko-compiler"))
        );
        assert_eq!(
            std::fs::read_to_string(path).expect("should read"),
            "v0.1.2"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_without_a_version_gives_the_latest() {
        // as text `v0.9.0` sorts after `v0.10.0`, so this is the order that catches a text sort
        let store = store_with_binaries(
            "bin-yield-latest",
            &[
                ("kioko-compiler", "v0.9.0"),
                ("kioko-compiler", "v0.10.0"),
                ("kioko-compiler", "v0.2.0"),
            ],
        );

        let path = yield_path_core(&store, "kioko-compiler", None).expect("should yield");

        assert_eq!(
            std::fs::read_to_string(path).expect("should read"),
            "v0.10.0"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_finds_a_binary_inside_a_directory_of_the_version() {
        let store = store_with_packages("bin-yield-nested", &[("kioko-compiler", "v0.1.2")]);
        let nested = store
            .base_path
            .join("bin/kioko-compiler/v0.1.2/kioko-compiler-v0.1.2");
        std::fs::create_dir_all(&nested).expect("should create");
        std::fs::write(nested.join(binary_name("kioko-compiler")), "nested").expect("should write");

        let path = yield_path_core(&store, "kioko-compiler", None).expect("should yield");

        assert_eq!(path, nested.join(binary_name("kioko-compiler")));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_a_missing_version_is_an_error() {
        let store = store_with_binaries("bin-yield-no-version", &[("kioko-compiler", "v0.1.2")]);

        let error = yield_path_core(&store, "kioko-compiler", Some("v9.9.9"))
            .expect_err("should not find the version");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(
            error.to_string(),
            "the local package `kioko-compiler` has no version `v9.9.9`"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_a_missing_package_is_an_error() {
        let store = store_with_binaries("bin-yield-no-package", &[("kioko-compiler", "v0.1.2")]);

        let error = yield_path_core(&store, "nope", None).expect_err("should not find it");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(error.to_string(), "there is no local package named `nope`");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_yield_a_version_with_no_binary_is_an_error() {
        let store = store_with_packages("bin-yield-no-binary", &[("kioko-compiler", "v0.1.2")]);

        let error = yield_path_core(&store, "kioko-compiler", Some("v0.1.2"))
            .expect_err("should not find a binary");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
