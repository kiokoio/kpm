//! Prints the name of the selected Google Artifact Registry profile.
use crate::routes::CliResult;
use kpm_core::{api::profiles::read_meta::read_meta, models::profile::Provider};

pub fn selected() -> CliResult {
    if let Some(name) = read_meta(Provider::Google)?.selected {
        println!("{name}");
    }
    Ok(())
}
