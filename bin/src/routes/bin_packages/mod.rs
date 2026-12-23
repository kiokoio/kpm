//! Defines the routes for binaries in the local store and on a registry.
pub mod create;
pub mod delete;
pub mod interface;
pub mod list_local;
pub mod list_remote;
pub mod list_versions_local;
pub mod list_versions_remote;
pub mod pull_latest;
pub mod pull_version;
pub mod push;
pub mod run;
pub mod yield_path;

use crate::routes::CliResult;
use interface::BinCmd;

pub async fn bin_route(cmd: BinCmd) -> CliResult {
    match cmd {
        BinCmd::Create { package, version } => create::create(package, version),
        BinCmd::Delete { package, version } => delete::delete(package, version),
        BinCmd::ListLocal => list_local::list_local(),
        BinCmd::ListRemote { remote } => list_remote::list_remote(remote).await,
        BinCmd::ListVersionsLocal { package } => list_versions_local::list_versions_local(package),
        BinCmd::ListVersionsRemote { package, remote } => {
            list_versions_remote::list_versions_remote(package, remote).await
        }
        BinCmd::PullLatest { package, remote } => pull_latest::pull_latest(package, remote).await,
        BinCmd::PullVersion {
            package,
            version,
            remote,
        } => pull_version::pull_version(package, version, remote).await,
        BinCmd::Push {
            package,
            version,
            binary,
            target,
            remote,
        } => push::push(package, version, binary, target, remote).await,
        BinCmd::Run { version, command } => run::run(version, command),
        BinCmd::YieldPath { package, version } => yield_path::yield_path(package, version),
    }
}
