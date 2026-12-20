//! Deletes a version of a package from the local store.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::delete::delete_package;

pub fn delete(package: String, version: String) -> CliResult {
    delete_package(&package, &version)?;
    println!("deleted {package} {version}");
    Ok(())
}
