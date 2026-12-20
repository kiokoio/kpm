//! Creates a Google Artifact Registry profile.
use super::interface::GoogleRepositoryArgs;
use crate::routes::CliResult;
use kpm_core::api::profiles::create::create_profile;

pub fn create(name: String, repository: GoogleRepositoryArgs) -> CliResult {
    create_profile(repository.into(), &name)?;
    println!("created the google profile {name}");
    Ok(())
}
