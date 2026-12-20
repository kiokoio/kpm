//! Defines the routes for Google Artifact Registry profiles.
pub mod create;
pub mod delete;
pub mod edit;
pub mod get;
pub mod interface;
pub mod list;
pub mod select;
pub mod selected;

use crate::routes::CliResult;
use interface::GoogleProfileCmd;

pub fn google_profile_route(cmd: GoogleProfileCmd) -> CliResult {
    match cmd {
        GoogleProfileCmd::Create { name, repository } => create::create(name, repository),
        GoogleProfileCmd::Delete { name } => delete::delete(name),
        GoogleProfileCmd::Edit { name, repository } => edit::edit(name, repository),
        GoogleProfileCmd::Get { name } => get::get(name),
        GoogleProfileCmd::List => list::list(),
        GoogleProfileCmd::Select { name } => select::select(name),
        GoogleProfileCmd::Selected => selected::selected(),
    }
}
