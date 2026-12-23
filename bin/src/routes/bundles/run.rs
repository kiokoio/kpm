//! Runs a file of a bundle with this terminal as its input and output.
use crate::routes::{
    CliResult,
    bin_packages::run::{finish, next_name},
};
use kpm_core::api::bundles::runs::inherited_stdio::run_inherited_stdio;
use std::ffi::OsString;

pub fn run(version: Option<String>, command: Vec<OsString>) -> CliResult {
    // the first word is the bundle, the second is the file to run, and the rest is for the file
    let mut command = command.into_iter();
    let package = next_name(&mut command, "bundle")?;
    let file = next_name(&mut command, "file")?;
    finish(run_inherited_stdio(
        &package,
        version.as_deref(),
        &file,
        command,
    )?)
}
