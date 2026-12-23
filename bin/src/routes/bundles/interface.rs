//! CLI interface for the bundle commands.
use crate::args::RemoteArgs;
use clap::Subcommand;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Subcommand, Debug)]
pub enum BundleCmd {
    #[command(
        about = "Create an empty directory for a version of a bundle.",
        long_about = "Create an empty directory for a version of a bundle in the local store, and print its path.\n\n\
A pull does this itself; this is for putting a bundle in the store by hand. The bundle needs a\n\
`manifest.json` listing its files.\n\n\
Examples:\n  \
kpm bundle create my-files v0.1.0"
    )]
    Create {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[arg(help = "The version of the bundle.")]
        version: String,
    },
    #[command(
        about = "Delete a version of a bundle from the local store.",
        long_about = "Delete a version of a bundle from the local store.\n\n\
When it is the bundle's last version, the bundle's own directory goes too.\n\n\
Examples:\n  \
kpm bundle delete my-files v0.1.0"
    )]
    Delete {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[arg(help = "The version to delete.")]
        version: String,
    },
    #[command(
        about = "List the bundles in the local store.",
        long_about = "List the bundles in the local store, one per line.\n\n\
Examples:\n  \
kpm bundle list-local"
    )]
    ListLocal,
    #[command(
        about = "List the packages a registry holds.",
        long_about = "List the packages in a profile's registry repository, one per line.\n\n\
A registry does not say which packages are bundles, so any binaries in the repository are\n\
listed too.\n\n\
Examples:\n  \
kpm bundle list-remote\n  \
kpm bundle list-remote --profile test"
    )]
    ListRemote {
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "List the versions of a bundle in the local store.",
        long_about = "List the versions of a bundle in the local store, one per line.\n\n\
Examples:\n  \
kpm bundle list-versions-local my-files"
    )]
    ListVersionsLocal {
        #[arg(help = "The name of the bundle.")]
        package: String,
    },
    #[command(
        about = "List the versions of a bundle a registry holds.",
        long_about = "List the versions of a bundle in a profile's registry repository, one per line.\n\n\
Examples:\n  \
kpm bundle list-versions-remote my-files\n  \
kpm bundle list-versions-remote my-files --profile test"
    )]
    ListVersionsRemote {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Pull the latest version of a bundle.",
        long_about = "Pull the latest version of a bundle into the local store, and print the path of its directory.\n\n\
Examples:\n  \
kpm bundle pull-latest my-files\n  \
kpm bundle pull-latest my-files --profile test"
    )]
    PullLatest {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Pull one version of a bundle.",
        long_about = "Pull one version of a bundle into the local store, and print the path of its directory.\n\n\
The download is checked against the checksum published beside it. A version already in the\n\
store is not pulled again.\n\n\
Examples:\n  \
kpm bundle pull-version my-files v0.1.0\n  \
kpm bundle pull-version my-files v0.1.0 --profile test"
    )]
    PullVersion {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[arg(help = "The version to pull.")]
        version: String,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Push a directory as a version of a bundle.",
        long_about = "Push a directory to a profile's registry repository as a version of a bundle.\n\n\
With a `manifest.json` in the directory, only the files it lists are pushed. Without one, every\n\
file is, except hidden ones such as `.env`, and the bundle is given a manifest listing them. A\n\
version already on the registry is never replaced.\n\n\
Examples:\n  \
kpm bundle push my-files v0.1.0 path/to/my-files\n  \
kpm bundle push my-files v0.1.0 path/to/my-files --profile test"
    )]
    Push {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[arg(help = "The version to push.")]
        version: String,
        #[arg(help = "The path of the directory.")]
        directory: PathBuf,
        #[command(flatten)]
        remote: RemoteArgs,
    },
    #[command(
        about = "Run a file of a bundle.",
        long_about = "Run a file of a bundle from the local store, with this terminal as its input and output.\n\n\
The file is named as it is in the bundle's manifest, or by its path there when more than one\n\
file has the name. Everything after it is given to the file untouched, so `--version` has to\n\
come before the bundle's name. kpm exits with the file's exit code.\n\n\
Examples:\n  \
kpm bundle run my-tools convert --help\n  \
kpm bundle run --version v0.1.0 my-tools linux/convert model.txt",
        trailing_var_arg = true
    )]
    Run {
        #[arg(
            short = 'v',
            long,
            help = "The version to run. Omit for the latest local version."
        )]
        version: Option<String>,
        // one argument holds the bundle, the file and what follows them, so that nothing after
        // the bundle's name is read as an option of kpm, `--help` and `-v` included
        #[arg(
            required = true,
            num_args = 2..,
            allow_hyphen_values = true,
            value_names = ["BUNDLE", "FILE [ARGS]"],
            help = "The name of the bundle, the file to run, then the arguments to give it."
        )]
        command: Vec<OsString>,
    },
    #[command(
        about = "Print the path of a file of a bundle.",
        long_about = "Print the full path of a file of a bundle in the local store.\n\n\
The file is named as it is in the bundle's manifest, or by its path there when more than one\n\
file has the name.\n\n\
Examples:\n  \
kpm bundle yield-path my-files notes.txt\n  \
kpm bundle yield-path my-files docs/notes.txt --version v0.1.0"
    )]
    YieldPath {
        #[arg(help = "The name of the bundle.")]
        package: String,
        #[arg(help = "The name of the file, or its path in the bundle.")]
        file: String,
        #[arg(
            short = 'v',
            long,
            help = "The version to look in. Omit for the latest local version."
        )]
        version: Option<String>,
    },
}
