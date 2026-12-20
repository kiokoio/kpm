//! Lists the versions of a package in the local store.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::list_versions_local::list_local_versions;

pub fn list_versions_local(package: String) -> CliResult {
    for version in list_local_versions(&package)? {
        println!("{version}");
    }
    Ok(())
}
