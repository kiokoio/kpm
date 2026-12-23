//! Creates the directory of a version of a bundle in the local store.
//!
//! The directory is `bundle/<package>/<version>` under the store's root.
use crate::{
    api::bin_packages::create::create_package_of_type_core,
    local_store::{PathResult, dirs::PackageManagerStore, paths::PathType},
};

/// Creates the directory of a version of a bundle, or leaves it as it is when it is already
/// there.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version of the package
pub fn create_package(package: &str, version: &str) -> PathResult {
    let store = PackageManagerStore::new()?;
    create_package_core(&store, package, version)
}

/// Creates the directory of a version of a bundle in a store given to it, so a test can use a
/// store of its own.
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
    create_package_of_type_core(store, PathType::Bundles, package, version)
}
