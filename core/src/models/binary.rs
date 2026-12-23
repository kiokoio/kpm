//! The file name of a binary on the registry, and the parts it is made of.
use super::error::ModelError;
use super::os::OperatingSystem;

/// The meta data around a binary that is pulled or pushed to a package.
pub struct BinaryMeta {
    /// The version of the package, as tagged on the registry.
    pub version: String,
    /// The name of the package the binary belongs to.
    pub package_name: String,
    /// The operating system and chip design the binary is built for.
    pub os: OperatingSystem,
    /// The extension of the file.
    pub package_extension: BinaryExtension,
}

impl BinaryMeta {
    /// Parses a file name from the registry into its parts.
    ///
    /// # Arguments
    /// * `file_name` - the file name, `<package>-<version>-<target><extension>`
    /// * `package_name` - the name of the package the file belongs to
    ///
    /// # Returns
    /// The parts of the file name, or an error when the name does not follow the convention.
    pub fn new(file_name: &str, package_name: &str) -> Result<Self, ModelError> {
        let (stem, package_extension) = strip_extension(file_name)?;
        let version_stub = strip_package_name(stem, &package_name)?;
        let (version, os) = strip_os_and_extract_version(version_stub)?;
        Ok(Self {
            version: version.into(),
            package_name: package_name.into(),
            os,
            package_extension,
        })
    }
}

impl From<&BinaryMeta> for String {
    fn from(value: &BinaryMeta) -> Self {
        let os: String = (&value.os).into();
        let package_extension: String = (&value.package_extension).into();
        format!(
            "{}-{}-{}{}",
            value.package_name, value.version, os, package_extension
        )
    }
}

/// The extensions a file of a binary can have on the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryExtension {
    /// A `.tar.gz` archive.
    Tar,
    /// A `.zip` archive.
    Zip,
    /// The `.tar.gz.sha256` checksum of a `.tar.gz` archive.
    TarSha,
    /// The `.zip.sha256` checksum of a `.zip` archive.
    ZipSha,
}

impl BinaryExtension {
    /// Every extension.
    pub const ALL: [BinaryExtension; 4] = [
        BinaryExtension::Tar,
        BinaryExtension::Zip,
        BinaryExtension::TarSha,
        BinaryExtension::ZipSha,
    ];

    /// Gives the extension of the archive a binary is published in for an operating system.
    ///
    /// # Arguments
    /// * `os` - the operating system the binary is built for
    ///
    /// # Returns
    /// `.zip` for Windows, `.tar.gz` for everything else.
    pub fn archive_for(os: OperatingSystem) -> Self {
        match os {
            OperatingSystem::WindowsX86 => BinaryExtension::Zip,
            _ => BinaryExtension::Tar,
        }
    }
}

impl From<&BinaryExtension> for String {
    /// Gives the extension as it is written in a file name, dot included.
    ///
    /// # Arguments
    /// * `value` - the extension to write out
    ///
    /// # Returns
    /// The extension as a string.
    fn from(value: &BinaryExtension) -> Self {
        match value {
            BinaryExtension::Tar => ".tar.gz",
            BinaryExtension::Zip => ".zip",
            BinaryExtension::TarSha => ".tar.gz.sha256",
            BinaryExtension::ZipSha => ".zip.sha256",
        }
        .to_string()
    }
}

/// Removes the extension from a file name.
///
/// # Arguments
/// * `file_name` - the file name to remove the extension from
///
/// # Returns
/// The file name without its extension and the extension found, or an error when the extension
/// is not a supported one.
pub fn strip_extension(file_name: &str) -> Result<(&str, BinaryExtension), ModelError> {
    for extension in BinaryExtension::ALL {
        let extension_str: String = (&extension).into();
        if let Some(stem) = file_name.strip_suffix(&extension_str) {
            return Ok((stem, extension));
        }
    }
    Err(ModelError::Binary(format!(
        "extension of {file_name} is not supported for binary download"
    )))
}

/// Removes the package name from the front of a file name's stem.
///
/// # Arguments
/// * `stem` - the file name without its extension
/// * `package_name` - the name of the package expected at the front
///
/// # Returns
/// What follows the package name, or an error when the stem does not start with it.
fn strip_package_name<'a>(stem: &'a str, package_name: &str) -> Result<&'a str, ModelError> {
    if let Some(version_stub) = stem.strip_prefix(package_name) {
        return Ok(version_stub);
    }
    Err(ModelError::Binary(format!(
        "package name {} is not in the file name",
        package_name
    )))
}

/// Removes the operating system from the end of a version stub and gives the version left.
///
/// # Arguments
/// * `version_stub` - the stem without its package name, `-<version>-<target>`
///
/// # Returns
/// The version and the operating system, or an error when the operating system is not a
/// supported one or there is no version in front of it.
fn strip_os_and_extract_version<'a>(
    version_stub: &'a str,
) -> Result<(&'a str, OperatingSystem), ModelError> {
    for os in OperatingSystem::ALL {
        let os_str: String = (&os).into();
        if let Some(hyphenated) = version_stub.strip_suffix(&os_str) {
            // the version sits between two hyphens: `-<version>-`
            let version = hyphenated
                .strip_prefix('-')
                .and_then(|rest| rest.strip_suffix('-'))
                .filter(|version| !version.is_empty());
            return match version {
                Some(version) => Ok((version, os)),
                None => Err(ModelError::Binary(format!(
                    "no version between the package name and {os_str}, found `{hyphenated}`"
                ))),
            };
        }
    }

    Err(ModelError::Binary("OS not supported".into()))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;

    fn setup() -> [(String, String, BinaryExtension); 4] {
        let tar_name_str = "kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz".to_string();
        let zip_name_str = "kioko-compiler-v0.1.2-x86_64-pc-windows-msvc.zip".to_string();
        let tar_sha_name_str =
            "kioko-compiler-v0.1.2-aarch64-apple-darwin.tar.gz.sha256".to_string();
        let zip_sha_name_str =
            "kioko-compiler-v0.1.2-x86_64-pc-windows-msvc.zip.sha256".to_string();
        [
            (
                tar_name_str,
                "kioko-compiler".to_string(),
                BinaryExtension::Tar,
            ),
            (
                zip_name_str,
                "kioko-compiler".to_string(),
                BinaryExtension::Zip,
            ),
            (
                tar_sha_name_str,
                "kioko-compiler".to_string(),
                BinaryExtension::TarSha,
            ),
            (
                zip_sha_name_str,
                "kioko-compiler".to_string(),
                BinaryExtension::ZipSha,
            ),
        ]
    }

    /// Tests the individual functions
    #[test]
    fn test_from_binary_tar_name() {
        for (file_name, package_name, expected_extension) in setup() {
            let (stem, extension) = strip_extension(&file_name).expect("strip extension");
            assert_eq!(extension, expected_extension, "extension of {file_name}");
            assert!(
                stem.starts_with(&package_name),
                "{stem} should start with {package_name}"
            );
            assert!(
                stem.ends_with("-aarch64-apple-darwin")
                    || stem.ends_with("-x86_64-pc-windows-msvc"),
                "{stem} should end with its target"
            );

            let version_stub =
                strip_package_name(stem, &package_name).expect("should strip package name");

            let (version, os) = strip_os_and_extract_version(version_stub).expect("strip the os");
            assert_eq!(version, "v0.1.2", "version of {file_name}");
            let expected_os = match expected_extension {
                BinaryExtension::Tar | BinaryExtension::TarSha => OperatingSystem::MacArm,
                BinaryExtension::Zip | BinaryExtension::ZipSha => OperatingSystem::WindowsX86,
            };
            assert_eq!(os, expected_os, "os of {file_name}");
        }
    }

    #[test]
    fn test_constructor() {
        for (file_name, package_name, expected_extension) in setup() {
            let binary_meta = BinaryMeta::new(&file_name, &package_name).expect("construct");
            let expected_os = match expected_extension {
                BinaryExtension::Tar | BinaryExtension::TarSha => OperatingSystem::MacArm,
                BinaryExtension::Zip | BinaryExtension::ZipSha => OperatingSystem::WindowsX86,
            };

            assert_eq!(binary_meta.version, "v0.1.2", "version of {file_name}");
            assert_eq!(binary_meta.package_name, package_name);
            assert_eq!(binary_meta.os, expected_os, "os of {file_name}");
            assert_eq!(
                binary_meta.package_extension, expected_extension,
                "extension of {file_name}"
            );
            let new_file_name: String = (&binary_meta).into();
            assert_eq!(file_name, new_file_name);
        }
    }

    #[test]
    fn test_constructor_rejects_a_malformed_version() {
        for file_name in [
            // no version
            "kioko-compiler-aarch64-apple-darwin.tar.gz",
            // nothing at all between the package name and the target
            "kioko-compileraarch64-apple-darwin.tar.gz",
            // an empty version
            "kioko-compiler--aarch64-apple-darwin.tar.gz",
            // no hyphen before the version
            "kioko-compilerv0.1.2-aarch64-apple-darwin.tar.gz",
            // no hyphen after the version
            "kioko-compiler-v0.1.2aarch64-apple-darwin.tar.gz",
            // something other than hyphens around the version
            "kioko-compilerXv0.1.2Yaarch64-apple-darwin.tar.gz",
        ] {
            let outcome = BinaryMeta::new(file_name, "kioko-compiler");

            assert!(outcome.is_err(), "{file_name} should be rejected");
        }
    }

    #[test]
    fn test_constructor_keeps_hyphens_inside_the_version() {
        let binary_meta = BinaryMeta::new(
            "kioko-compiler-v0.2.0-rc.1-aarch64-apple-darwin.tar.gz",
            "kioko-compiler",
        )
        .expect("construct");

        assert_eq!(binary_meta.version, "v0.2.0-rc.1");
    }
}
