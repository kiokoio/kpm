//! The machines a binary is built for, as C names them.
use super::errors::FfiError;
use kpm_core::models::{error::RegistryError, os::OperatingSystem};

/// Reads the target C named.
///
/// # Arguments
/// * `target` - the target as it is written in the names of archives, such as
///   `aarch64-apple-darwin`, or `None` for this machine's own
///
/// # Returns
/// The operating system, or an error when there is no such target or this machine has none.
pub fn target_from(target: Option<&str>) -> Result<OperatingSystem, FfiError> {
    match target {
        Some(target) => OperatingSystem::try_from(target)
            .map_err(|error| FfiError::invalid_argument(RegistryError::from(error).to_string())),
        None => Ok(OperatingSystem::current().map_err(RegistryError::from)?),
    }
}
