pub mod create;
pub mod delete;
pub mod list_local;
pub mod list_remote;
pub mod list_versions_local;
pub mod list_versions_remote;
pub mod pull_latest;
pub mod pull_version;
pub mod push_version;
pub mod runs;
pub mod yield_path;

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::{
        create::create_package_core, delete::delete_package_core,
        list_local::list_local_packages_core, list_versions_local::list_local_versions_core,
    };
    use crate::api::bin_packages::create::create_package_core as create_binary_core;
    use crate::test_utils::store::temp_store;
    use std::fs::remove_dir_all;

    /// The functions for the local store share their logic with the ones for binaries, which
    /// is tested there. What is left to test is that they work on bundles.
    #[test]
    fn test_local_functions_work_on_bundles_and_not_binaries() {
        let store = temp_store("bundle-local");
        let binary = create_binary_core(&store, "shared", "v9.9.9").expect("should create");

        let bundle = create_package_core(&store, "shared", "v0.1.2").expect("should create");
        assert_eq!(bundle, store.base_path.join("bundle/shared/v0.1.2"));
        let packages = list_local_packages_core(&store).expect("should list");
        assert_eq!(packages, vec!["shared"]);
        let versions = list_local_versions_core(&store, "shared").expect("should list");
        assert_eq!(versions, vec!["v0.1.2"]);

        delete_package_core(&store, "shared", "v0.1.2").expect("should delete");
        let packages = list_local_packages_core(&store).expect("should list");
        assert!(packages.is_empty());
        assert!(binary.is_dir());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
