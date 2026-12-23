//! Defines the routes for bundles in the local store and on a registry.
pub mod create;
pub mod delete;
pub mod interface;
pub mod list_local;
pub mod list_versions_local;
pub mod pull_latest;
pub mod pull_version;
pub mod push;
pub mod run;
pub mod yield_path;

use crate::routes::{
    CliResult,
    // a registry lists bundles and binaries the same way
    bin_packages::{list_remote::list_remote, list_versions_remote::list_versions_remote},
};
use interface::BundleCmd;

pub async fn bundle_route(cmd: BundleCmd) -> CliResult {
    match cmd {
        BundleCmd::Create { package, version } => create::create(package, version),
        BundleCmd::Delete { package, version } => delete::delete(package, version),
        BundleCmd::ListLocal => list_local::list_local(),
        BundleCmd::ListRemote { remote } => list_remote(remote).await,
        BundleCmd::ListVersionsLocal { package } => {
            list_versions_local::list_versions_local(package)
        }
        BundleCmd::ListVersionsRemote { package, remote } => {
            list_versions_remote(package, remote).await
        }
        BundleCmd::PullLatest { package, remote } => {
            pull_latest::pull_latest(package, remote).await
        }
        BundleCmd::PullVersion {
            package,
            version,
            remote,
        } => pull_version::pull_version(package, version, remote).await,
        BundleCmd::Push {
            package,
            version,
            directory,
            remote,
        } => push::push(package, version, directory, remote).await,
        BundleCmd::Run { version, command } => run::run(version, command),
        BundleCmd::YieldPath {
            package,
            file,
            version,
        } => yield_path::yield_path(package, file, version),
    }
}
