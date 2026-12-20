//! Lists the Google Artifact Registry profiles.
use crate::routes::CliResult;
use kpm_core::{
    api::profiles::{list::list_profiles, read_meta::read_meta},
    models::profile::Provider,
};

pub fn list() -> CliResult {
    let selected = read_meta(Provider::Google)?.selected;
    for name in list_profiles(Provider::Google)? {
        let mark = if selected.as_deref() == Some(name.as_str()) {
            "*"
        } else {
            " "
        };
        println!("{mark} {name}");
    }
    Ok(())
}
