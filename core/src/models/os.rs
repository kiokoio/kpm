//! The operating systems and chip designs a binary can be built for.
use super::error::ModelError;

/// An operating system paired with the chip design it runs on. Arm is the 64-bit `aarch64`,
/// x86 is the 64-bit `x86_64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingSystem {
    /// macOS on Apple silicon
    MacArm,
    /// macOS on Intel
    MacX86,
    /// Linux on Arm
    LinuxArm,
    /// Linux on Intel or AMD
    LinuxX86,
    /// Windows on Intel or AMD
    WindowsX86,
}

impl OperatingSystem {
    pub const ALL: [OperatingSystem; 5] = [
        OperatingSystem::MacArm,
        OperatingSystem::MacX86,
        OperatingSystem::LinuxArm,
        OperatingSystem::LinuxX86,
        OperatingSystem::WindowsX86,
    ];
}

impl OperatingSystem {
    pub fn current() -> Result<Self, ModelError> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => Ok(OperatingSystem::MacArm),
            ("macos", "x86_64") => Ok(OperatingSystem::MacX86),
            ("linux", "aarch64") => Ok(OperatingSystem::LinuxArm),
            ("linux", "x86_64") => Ok(OperatingSystem::LinuxX86),
            ("windows", "x86_64") => Ok(OperatingSystem::WindowsX86),
            (os, arch) => Err(ModelError::Binary(format!(
                "{os} on {arch} is not supported"
            ))),
        }
    }
}

impl From<&OperatingSystem> for String {
    fn from(value: &OperatingSystem) -> Self {
        match value {
            OperatingSystem::MacArm => "aarch64-apple-darwin",
            OperatingSystem::MacX86 => "x86_64-apple-darwin",
            OperatingSystem::LinuxArm => "aarch64-unknown-linux-gnu",
            OperatingSystem::LinuxX86 => "x86_64-unknown-linux-gnu",
            OperatingSystem::WindowsX86 => "x86_64-pc-windows-msvc",
        }
        .to_string()
    }
}

impl TryFrom<&str> for OperatingSystem {
    type Error = ModelError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "aarch64-apple-darwin" => Ok(OperatingSystem::MacArm),
            "x86_64-apple-darwin" => Ok(OperatingSystem::MacX86),
            "aarch64-unknown-linux-gnu" => Ok(OperatingSystem::LinuxArm),
            "x86_64-unknown-linux-gnu" => Ok(OperatingSystem::LinuxX86),
            "x86_64-pc-windows-msvc" => Ok(OperatingSystem::WindowsX86),
            _ => Err(ModelError::Binary(format!(
                "target {value} is not a supported operating system"
            ))),
        }
    }
}
