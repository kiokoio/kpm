//! Runs a package's binary with this terminal as its input and output.
use crate::routes::CliResult;
use kpm_core::api::bin_packages::runs::inherited_stdio::run_inherited_stdio;
use std::error::Error;
use std::ffi::OsString;
use std::process::ExitStatus;

pub fn run(version: Option<String>, command: Vec<OsString>) -> CliResult {
    // the first word is the package and the rest is for its binary
    let mut command = command.into_iter();
    let package = next_name(&mut command, "package")?;
    finish(run_inherited_stdio(&package, version.as_deref(), command)?)
}

/// Takes the next word of a command as a name.
///
/// # Arguments
/// * `command` - the words of the command that are left
/// * `what` - what the word names, for the error when it is missing or is not text
pub fn next_name(
    command: &mut impl Iterator<Item = OsString>,
    what: &str,
) -> Result<String, Box<dyn Error>> {
    let name = command
        .next()
        .ok_or_else(|| format!("no {what} was named"))?
        .into_string()
        .map_err(|_| format!("the name of the {what} is not text"))?;
    Ok(name)
}

/// Finishes kpm the way the binary it ran finished.
///
/// # Arguments
/// * `status` - how the binary finished
pub fn finish(status: ExitStatus) -> CliResult {
    if status.success() {
        return Ok(());
    }
    // the binary has said what went wrong itself, so its exit code is passed on with nothing
    // printed; a binary stopped by a signal has no code
    std::process::exit(status.code().unwrap_or(1));
}
