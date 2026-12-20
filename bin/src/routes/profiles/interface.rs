//! CLI interface for the profile commands.
use super::google::interface::GoogleProfileCmd;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ProfileCmd {
    #[command(subcommand, about = "Manage profiles for Google Artifact Registry")]
    Google(GoogleProfileCmd),
}
