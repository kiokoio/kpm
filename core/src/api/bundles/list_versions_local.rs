//! Lists the versions of a bundle in the local store.
use crate::{
    api::bin_packages::list_versions_local::list_local_versions_of_type_core,
    local_store::{dirs::PackageManagerStore, paths::PathType},
};
use std::io::Error;

/// Lists the versions of a bundle in the local store, in alphabetical order.
///
/// # Arguments
/// * `package` - the name of the package
pub fn list_local_versions(package: &str) -> Result<Vec<String>, Error> {
    let store = PackageManagerStore::new()?;
    list_local_versions_core(&store, package)
}

/// Lists the versions of a bundle in a store given to it, so a test can use a store of its
/// own. A bundle that is not in the store is an error.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
pub fn list_local_versions_core(
    store: &PackageManagerStore,
    package: &str,
) -> Result<Vec<String>, Error> {
    list_local_versions_of_type_core(store, PathType::Bundles, package)
}
