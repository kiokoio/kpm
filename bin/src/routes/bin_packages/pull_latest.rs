//! Pulls the latest version of a package into the local store.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bin_packages::pull_latest::pull_latest as pull_latest_package;

pub async fn pull_latest(package: String, remote: RemoteArgs) -> CliResult {
    let binary =
        pull_latest_package(remote.provider.into(), remote.profile.as_deref(), &package).await?;
    println!("{}", binary.display());
    Ok(())
}
