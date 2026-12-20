//! Runs a package's binary with this terminal as its input and output.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::runs::inherited_stdio::run_inherited_stdio;
use std::ffi::OsString;

pub fn run(version: Option<String>, command: Vec<OsString>) -> CliResult {
    // the first word is the package and the rest is for its binary
    let mut command = command.into_iter();
    let package = command
        .next()
        .ok_or("no package was named")?
        .into_string()
        .map_err(|_| "the name of the package is not text")?;

    let status = run_inherited_stdio(&package, version.as_deref(), command)?;
    if status.success() {
        return Ok(());
    }
    // the binary has said what went wrong itself, so its exit code is passed on with nothing
    // printed; a binary stopped by a signal has no code
    std::process::exit(status.code().unwrap_or(1));
}
