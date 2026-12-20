//! Pulls one version of a package into the local store.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bin_packages::pull_version::pull_version as pull_package_version;

pub async fn pull_version(package: String, version: String, remote: RemoteArgs) -> CliResult {
    let binary = pull_package_version(
        remote.provider.into(),
        remote.profile.as_deref(),
        &package,
        &version,
    )
    .await?;
    println!("{}", binary.display());
    Ok(())
}
