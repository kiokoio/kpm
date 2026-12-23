//! Pulls one version of a bundle into the local store.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bundles::pull_version::pull_version as pull_package_version;

pub async fn pull_version(package: String, version: String, remote: RemoteArgs) -> CliResult {
    let directory = pull_package_version(
        remote.provider.into(),
        remote.profile.as_deref(),
        &package,
        &version,
    )
    .await?;
    println!("{}", directory.display());
    Ok(())
}
