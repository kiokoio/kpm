//! Defines the routes for profiles, one directory per provider.
pub mod google;
pub mod interface;

use crate::routes::CliResult;
use interface::ProfileCmd;

pub fn profile_route(cmd: ProfileCmd) -> CliResult {
    match cmd {
        ProfileCmd::Google(google_cmd) => google::google_profile_route(google_cmd),
    }
}
