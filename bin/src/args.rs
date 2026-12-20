//! Arguments shared by more than one command.
use clap::{Args, ValueEnum};
use kpm_core::models::profile::Provider;

/// The registries a command can talk to, as they are written on the command line.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ProviderArg {
    /// Google Artifact Registry.
    Google,
}

impl From<ProviderArg> for Provider {
    fn from(value: ProviderArg) -> Self {
        match value {
            ProviderArg::Google => Provider::Google,
        }
    }
}

/// Says which registry repository a command talks to.
#[derive(Args, Debug)]
pub struct RemoteArgs {
    #[arg(
        long,
        value_enum,
        default_value_t = ProviderArg::Google,
        help = "The registry provider."
    )]
    pub provider: ProviderArg,
    #[arg(
        short = 'p',
        long,
        help = "The profile to use. Omit for the provider's selected profile."
    )]
    pub profile: Option<String>,
}
