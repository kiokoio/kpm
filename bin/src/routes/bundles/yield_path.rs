//! Prints the path of a file of a bundle in the local store.
use crate::routes::CliResult;
use kpm_core::api::bundles::yield_path::yield_path as yield_file_path;

pub fn yield_path(package: String, file: String, version: Option<String>) -> CliResult {
    let path = yield_file_path(&package, version.as_deref(), &file)?;
    println!("{}", path.display());
    Ok(())
}
