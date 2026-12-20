//! CLI interface for the Google Artifact Registry profile commands.
use clap::{Args, Subcommand};
use kpm_core::models::profile::Profile;

/// Where a repository is on Google Artifact Registry.
#[derive(Args, Debug)]
pub struct GoogleRepositoryArgs {
    #[arg(long, help = "The Google Cloud project the repository is in.")]
    pub project: String,
    #[arg(
        short = 'l',
        long,
        help = "The location of the repository (e.g. europe-west2)."
    )]
    pub location: String,
    #[arg(short = 'r', long, help = "The name of the repository.")]
    pub repository: String,
}

impl From<GoogleRepositoryArgs> for Profile {
    fn from(value: GoogleRepositoryArgs) -> Self {
        Profile::new_google(&value.project, &value.location, &value.repository)
    }
}

#[derive(Subcommand, Debug)]
pub enum GoogleProfileCmd {
    #[command(
        about = "Create a profile.",
        long_about = "Create a profile pointing at a repository on Google Artifact Registry.\n\n\
Creating a profile does not select it.\n\n\
Examples:\n  \
kpm profile google create test --project my-project --location europe-west2 --repository my-repo"
    )]
    Create {
        #[arg(help = "The name to give the profile.")]
        name: String,
        #[command(flatten)]
        repository: GoogleRepositoryArgs,
    },
    #[command(
        about = "Delete a profile.",
        long_about = "Delete a profile. When it is the selected profile, no profile is selected afterwards.\n\n\
Examples:\n  \
kpm profile google delete test"
    )]
    Delete {
        #[arg(help = "The name of the profile.")]
        name: String,
    },
    #[command(
        about = "Replace what a profile points at.",
        long_about = "Replace the repository an existing profile points at.\n\n\
Examples:\n  \
kpm profile google edit test --project my-project --location europe-west2 --repository other-repo"
    )]
    Edit {
        #[arg(help = "The name of the profile.")]
        name: String,
        #[command(flatten)]
        repository: GoogleRepositoryArgs,
    },
    #[command(
        about = "Show a profile.",
        long_about = "Show the repository a profile points at.\n\n\
Examples:\n  \
kpm profile google get\n  \
kpm profile google get test"
    )]
    Get {
        #[arg(help = "The name of the profile. Omit for the selected profile.")]
        name: Option<String>,
    },
    #[command(
        about = "List the profiles.",
        long_about = "List the profiles, one per line. The selected profile is marked with `*`.\n\n\
Examples:\n  \
kpm profile google list"
    )]
    List,
    #[command(
        about = "Select the profile used when none is named.",
        long_about = "Select the profile that commands use when they are not given one.\n\n\
Examples:\n  \
kpm profile google select test"
    )]
    Select {
        #[arg(help = "The name of the profile.")]
        name: String,
    },
    #[command(
        about = "Print the name of the selected profile.",
        long_about = "Print the name of the selected profile. Prints nothing when none is selected.\n\n\
Examples:\n  \
kpm profile google selected"
    )]
    Selected,
}
