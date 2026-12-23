//! Pushes a directory to a registry as a version of a bundle.
use crate::{args::RemoteArgs, routes::CliResult};
use kpm_core::api::bundles::push_version::push_version;
use std::path::PathBuf;

pub async fn push(
    package: String,
    version: String,
    directory: PathBuf,
    remote: RemoteArgs,
) -> CliResult {
    push_version(
        remote.provider.into(),
        remote.profile.as_deref(),
        &package,
        &version,
        &directory,
    )
    .await?;
    println!("pushed {package} {version}");
    Ok(())
}
