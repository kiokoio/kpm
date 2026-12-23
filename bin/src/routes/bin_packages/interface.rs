//! CLI interface for the binary commands.
use crate::args::{RemoteArgs, TargetArg};
use clap::Subcommand;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Subcommand, Debug)]
pub enum BinCmd {
    #[command(
        about = "Create an empty directory for a version of a package.",
        long_about = "Create an empty directory for a version of a package in the local store, and print its path.\n\n\
A pull does this itself; this is for putting a binary in the store by hand.\n\n\
Examples:\n  \
kpm bin create kioko-compiler v0.1.2"
    )]
    Create {
        #[arg(help = "The name of the package.")]
        package: String,
        #[arg(help = "The version of the package.")]
        version: String,
    },
    #[command(
        about = "Delete a version of a package from the local store.",
        long_about = "Delete a version of a package from the local store.\n\n\
When it is the package's last version, the package's own directory goes too.\n\n\
Examples:\n  \
kpm bin delete kioko-compiler v0.1.2"
    )]
    Delete {
        #[arg(help = "The name of the package.")]
        package: String,
        #[arg(help = "The version to delete.")]
        version: String,
    },
    #[command(
        about = "List the packages in the local store.",
        long_about = "List the packages in the local store, one per line.\n\n\
Examples:\n  \
kpm bin list-local"
    )]
    ListLocal,
    #[command(
        about = "List the packages a registry holds.",
        long_about = "List the packages in a profile's registry repository, one per line.\n\n\
Examples:\n  \
kpm bin list-remote\n  \
kpm bin list-remote --profile test"
    )]
    ListRemote {
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "List the versions of a package in the local store.",
        long_about = "List the versions of a package in the local store, one per line.\n\n\
Examples:\n  \
kpm bin list-versions-local kioko-compiler"
    )]
    ListVersionsLocal {
        #[arg(help = "The name of the package.")]
        package: String,
    },
    #[command(
        about = "List the versions of a package a registry holds.",
        long_about = "List the versions of a package in a profile's registry repository, one per line.\n\n\
Examples:\n  \
kpm bin list-versions-remote kioko-compiler\n  \
kpm bin list-versions-remote kioko-compiler --profile test"
    )]
    ListVersionsRemote {
        #[arg(help = "The name of the package.")]
        package: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Pull the latest version of a package.",
        long_about = "Pull the latest version of a package for this machine into the local store, and print the path of its binary.\n\n\
Examples:\n  \
kpm bin pull-latest kioko-compiler\n  \
kpm bin pull-latest kioko-compiler --profile test"
    )]
    PullLatest {
        #[arg(help = "The name of the package.")]
        package: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Pull one version of a package.",
        long_about = "Pull one version of a package for this machine into the local store, and print the path of its binary.\n\n\
The download is checked against the checksum published beside it. A version already in the\n\
store is not pulled again.\n\n\
Examples:\n  \
kpm bin pull-version kioko-compiler v0.1.2\n  \
kpm bin pull-version kioko-compiler v0.1.2 --profile test"
    )]
    PullVersion {
        #[arg(help = "The name of the package.")]
        package: String,
        #[arg(help = "The version to pull.")]
        version: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Push a binary as a version of a package.",
        long_about = "Push a binary to a profile's registry repository as a version of a package.\n\n\
The file can have any name; it is pushed under the package's. A version holds one binary for\n\
each target, so push once for each you build. A binary already on the registry is never\n\
replaced.\n\n\
Examples:\n  \
kpm bin push my-tool v0.1.2 target/release/my-tool\n  \
kpm bin push my-tool v0.1.2 build/my-tool-linux --target x86_64-unknown-linux-gnu"
    )]
    Push {
        #[arg(help = "The name of the package.")]
        package: String,
        #[arg(help = "The version to push.")]
        version: String,
        #[arg(help = "The path of the binary.")]
        binary: PathBuf,
        #[arg(
            short = 't',
            long,
            value_enum,
            help = "The machine the binary was built for. Omit for this machine's own."
        )]
        target: Option<TargetArg>,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Run a package's binary.",
        long_about = "Run a package's binary from the local store, with this terminal as its input and output.\n\n\
Everything after the package name is given to the binary untouched, so `--version` has to\n\
come before the package name. kpm exits with the binary's exit code.\n\n\
Examples:\n  \
kpm bin run kioko-compiler --help\n  \
kpm bin run --version v0.1.2 kioko-compiler model.mel",
        trailing_var_arg = true
    )]
    Run {
        #[arg(
            short = 'v',
            long,
            help = "The version to run. Omit for the latest local version."
        )]
        version: Option<String>,
        // one argument holds the package and what follows it, so that nothing after the
        // package name is read as an option of kpm, `--help` and `-v` included
        #[arg(
            required = true,
            num_args = 1..,
            allow_hyphen_values = true,
            value_name = "PACKAGE [ARGS]",
            help = "The name of the package, then the arguments to give its binary."
        )]
        command: Vec<OsString>,
    },
    #[command(
        about = "Print the path of a package's binary.",
        long_about = "Print the full path of a package's binary in the local store, so it can be run directly.\n\n\
Examples:\n  \
kpm bin yield-path kioko-compiler\n  \
kpm bin yield-path kioko-compiler --version v0.1.2"
    )]
    YieldPath {
        #[arg(help = "The name of the package.")]
        package: String,
        #[arg(
            short = 'v',
            long,
            help = "The version to give the path of. Omit for the latest local version."
        )]
        version: Option<String>,
    },
}
