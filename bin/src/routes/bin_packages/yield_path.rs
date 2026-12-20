//! Prints the path of a package's binary in the local store.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::yield_path::yield_path as yield_binary_path;

pub fn yield_path(package: String, version: Option<String>) -> CliResult {
    let path = yield_binary_path(&package, version.as_deref())?;
    println!("{}", path.display());
    Ok(())
}
