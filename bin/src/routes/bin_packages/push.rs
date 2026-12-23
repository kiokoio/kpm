//! Pushes a binary to a registry as a version of a package.
use crate::{
    args::{RemoteArgs, TargetArg},
    routes::CliResult,
};
use kpm_core::{
    api::bin_packages::push_version::push_version,
    models::{error::RegistryError, os::OperatingSystem},
};
use std::path::PathBuf;

pub async fn push(
    package: String,
    version: String,
    binary: PathBuf,
    target: Option<TargetArg>,
    remote: RemoteArgs,
) -> CliResult {
    let os = match target {
        Some(target) => target.into(),
        None => OperatingSystem::current().map_err(RegistryError::from)?,
    };
    push_version(
        remote.provider.into(),
        remote.profile.as_deref(),
        &package,
        &version,
        os,
        &binary,
    )
    .await?;
    let target: String = (&os).into();
    println!("pushed {package} {version} for {target}");
    Ok(())
}
