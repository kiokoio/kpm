//! Lists the versions of a package a registry holds.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bin_packages::list_versions_remote::list_remote_versions;

pub async fn list_versions_remote(package: String, remote: RemoteArgs) -> CliResult {
    let versions =
        list_remote_versions(remote.provider.into(), remote.profile.as_deref(), &package).await?;
    for version in versions {
        println!("{version}");
    }
    Ok(())
}
