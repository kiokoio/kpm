//! Bundles for tests.
use super::bin_packages::tar_gz;
use super::store::temp_store;
use crate::api::bundles::create::create_package_core;
use crate::local_store::dirs::PackageManagerStore;
use std::fs::{create_dir_all, write};

/// The manifest of the bundle the tests use, with two files of the same name.
pub static MANIFEST: &[u8] = br#"{
    "files": [
        {"name": "mod.cad", "path": "wing/mod.cad"},
        {"name": "mod.cad", "path": "tail/mod.cad"},
        {"name": "wing.cad", "path": "wing/wing.cad"}
    ]
}"#;

/// Builds the archive of a whole bundle, holding the files in [`MANIFEST`].
///
/// # Returns
/// The bytes of the archive.
pub fn bundle_archive() -> Vec<u8> {
    tar_gz(&[
        ("manifest.json", MANIFEST),
        ("wing/mod.cad", b"a wing"),
        ("tail/mod.cad", b"a tail"),
        ("wing/wing.cad", b"a skin"),
    ])
}

/// Gives a store on its own temporary directory holding, for each package and version given, a
/// bundle of the files in [`MANIFEST`]. The contents of each file are the bundle's version.
///
/// # Arguments
/// * `test_name` - a name no other test uses
/// * `packages` - the package name and version of each bundle to create
///
/// # Returns
/// The store.
pub fn store_with_bundles(test_name: &str, packages: &[(&str, &str)]) -> PackageManagerStore {
    let store = temp_store(test_name);
    for (package, version) in packages {
        let directory = create_package_core(&store, package, version).expect("should create");
        write(directory.join("manifest.json"), MANIFEST).expect("should write");
        for path in ["wing/mod.cad", "tail/mod.cad", "wing/wing.cad"] {
            let file = directory.join(path);
            create_dir_all(file.parent().expect("should have a parent")).expect("should create");
            write(file, version).expect("should write");
        }
    }
    store
}
