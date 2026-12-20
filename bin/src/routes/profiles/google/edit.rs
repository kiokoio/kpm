//! Replaces what a Google Artifact Registry profile points at.
use super::interface::GoogleRepositoryArgs;
use crate::routes::CliResult;
use kpm_core::api::profiles::edit::edit_profile;

pub fn edit(name: String, repository: GoogleRepositoryArgs) -> CliResult {
    edit_profile(repository.into(), &name)?;
    println!("edited the google profile {name}");
    Ok(())
}
