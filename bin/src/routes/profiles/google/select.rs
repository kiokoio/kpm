//! Selects the Google Artifact Registry profile used when none is named.
use crate::routes::CliResult;
use kpm_core::{api::profiles::select::select_profile, models::profile::Provider};

pub fn select(name: String) -> CliResult {
    select_profile(Provider::Google, &name)?;
    println!("selected the google profile {name}");
    Ok(())
}
