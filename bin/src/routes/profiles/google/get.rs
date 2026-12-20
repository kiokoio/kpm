//! Shows a Google Artifact Registry profile.
use crate::routes::CliResult;
use kpm_core::{api::profiles::get::get_google_profile, models::profile::Profile};

pub fn get(name: Option<String>) -> CliResult {
    match get_google_profile(name.as_deref())? {
        Profile::Google {
            project,
            location,
            repository,
        } => {
            println!("project:    {project}");
            println!("location:   {location}");
            println!("repository: {repository}");
        }
    }
    Ok(())
}
