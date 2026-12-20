//! Lists the packages in the local store.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::list_local::list_local_packages;

pub fn list_local() -> CliResult {
    for package in list_local_packages()? {
        println!("{package}");
    }
    Ok(())
}
