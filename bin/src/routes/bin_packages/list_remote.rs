//! Lists the packages a registry holds.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bin_packages::list_remote::list_remote_packages;

pub async fn list_remote(remote: RemoteArgs) -> CliResult {
    let packages = list_remote_packages(remote.provider.into(), remote.profile.as_deref()).await?;
    for package in packages {
        println!("{package}");
    }
    Ok(())
}
