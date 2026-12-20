//! Creates the directory of a version of a package in the local store.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::create::create_package;

pub fn create(package: String, version: String) -> CliResult {
    let path = create_package(&package, &version)?;
    println!("{}", path.display());
    Ok(())
}
