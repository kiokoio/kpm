//! Arguments shared by more than one command.
use clap::{Args, ValueEnum};
use kpm_core::models::{os::OperatingSystem, profile::Provider};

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

/// The machines a binary can be pushed for, named as they are in the archives on a registry.
/// Windows is left out, since its archives cannot be packed yet.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum TargetArg {
    /// macOS on Apple silicon.
    #[value(name = "aarch64-apple-darwin")]
    MacArm,
    /// macOS on Intel.
    #[value(name = "x86_64-apple-darwin")]
    MacX86,
    /// Linux on arm64.
    #[value(name = "aarch64-unknown-linux-gnu")]
    LinuxArm,
    /// Linux on x86_64.
    #[value(name = "x86_64-unknown-linux-gnu")]
    LinuxX86,
}

impl From<TargetArg> for OperatingSystem {
    fn from(value: TargetArg) -> Self {
        match value {
            TargetArg::MacArm => OperatingSystem::MacArm,
            TargetArg::MacX86 => OperatingSystem::MacX86,
            TargetArg::LinuxArm => OperatingSystem::LinuxArm,
            TargetArg::LinuxX86 => OperatingSystem::LinuxX86,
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

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_a_target_is_written_as_it_is_on_the_registry() {
        for target in TargetArg::value_variants() {
            let written = target.to_possible_value().expect("should have a name");
            let on_registry: String = (&OperatingSystem::from(*target)).into();
            assert_eq!(written.get_name(), on_registry);
        }
    }
}
