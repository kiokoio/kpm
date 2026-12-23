//! Deletes the directory of a version of a bundle from the local store.
use crate::{
    api::bin_packages::delete::delete_package_of_type_core,
    local_store::{dirs::PackageManagerStore, paths::PathType},
};
use std::io::Error;

/// Deletes a version of a bundle from the local store. When it was the bundle's last version,
/// the bundle's directory goes with it.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to delete
pub fn delete_package(package: &str, version: &str) -> Result<(), Error> {
    let store = PackageManagerStore::new()?;
    delete_package_core(&store, package, version)
}

/// Deletes a version of a bundle from a store given to it, so a test can use a store of its
/// own. The version has to be there.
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
    delete_package_of_type_core(store, PathType::Bundles, package, version)
}
