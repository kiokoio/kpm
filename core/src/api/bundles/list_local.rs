//! Lists the bundles in the local store.
use crate::{
    api::bin_packages::list_local::list_local_packages_of_type_core,
    local_store::{dirs::PackageManagerStore, paths::PathType},
};
use std::io::Error;

/// Lists the names of the bundles in the local store, in alphabetical order.
pub fn list_local_packages() -> Result<Vec<String>, Error> {
    let store = PackageManagerStore::new()?;
    list_local_packages_core(&store)
}

/// Lists the names of the bundles in a store given to it, so a test can use a store of its
/// own. A store with no bundles directory yet has no bundles.
///
/// # Arguments
/// * `store` - the store to list the bundles of
pub fn list_local_packages_core(store: &PackageManagerStore) -> Result<Vec<String>, Error> {
    list_local_packages_of_type_core(store, PathType::Bundles)
}
