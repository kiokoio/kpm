//! The `kpm` command: pulls binaries from a registry into the local store, runs them, and pushes
//! new ones.
use crate::routes::{
    bin_packages::{bin_route, interface::BinCmd},
    bundles::{bundle_route, interface::BundleCmd},
    profiles::{interface::ProfileCmd, profile_route},
};
use clap::{Parser, Subcommand};
mod args;
mod routes;

#[derive(Parser, Debug)]
#[command(
    name = "kpm",
    about = "Package manager for binaries held in a registry.",
    long_about = "Package manager for binaries held in a registry.\n\n\
A profile says which registry repository to use, and a pulled binary is kept in the\n\
local store, one directory per package and version.\n\n\
Use `kpm <section> --help` to see commands for a section.\n\
Use `kpm <section> <command> --help` for command-specific help.\n\n\
Examples:\n  \
kpm profile google create test --project my-project --location europe-west2 --repository my-repo\n  \
kpm profile google select test\n  \
kpm bin pull-latest kioko-compiler\n  \
kpm bin run kioko-compiler --help\n  \
kpm bundle pull-latest my-files",
    version
)]
struct Cli {
    #[command(subcommand)]
    section: Section,
}

#[derive(Subcommand, Debug)]
enum Section {
    #[command(subcommand, about = "Pull, push, list, run and remove binaries")]
    Bin(BinCmd),
    #[command(
        subcommand,
        about = "Pull, push, list and remove bundles of files, and run files in them"
    )]
    Bundle(BundleCmd),
    #[command(
        subcommand,
        about = "Manage the profiles that say which registry to use"
    )]
    Profile(ProfileCmd),
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cli = Cli::parse();
    let result = match cli.section {
        Section::Bin(cmd) => bin_route(cmd).await,
        Section::Bundle(cmd) => bundle_route(cmd).await,
        Section::Profile(cmd) => profile_route(cmd),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_the_command_definitions_are_consistent() {
        Cli::command().debug_assert();
    }
}
