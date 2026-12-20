//! Deletes a Google Artifact Registry profile.
use crate::routes::CliResult;
use kpm_core::{api::profiles::delete::delete_profile, models::profile::Provider};

pub fn delete(name: String) -> CliResult {
    delete_profile(Provider::Google, &name)?;
    println!("deleted the google profile {name}");
    Ok(())
}
