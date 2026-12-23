use super::PathResult;
use std::path::{Component, Path};

/// The kinds of directory the store holds, each one a directory under the store's root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathType {
    /// The executables of packages.
    Bins,
    /// The bundles of files of packages.
    Bundles,
    /// The dynamic libraries of packages.
    Libs,
    /// The profiles of registries.
    Profiles,
}

impl PathType {
    /// Gives the name of the directory under the store's root.
    ///
    /// # Returns
    /// The directory name.
    pub fn dir_name(&self) -> &'static str {
        match self {
            PathType::Bins => "bin",
            PathType::Bundles => "bundle",
            PathType::Libs => "lib",
            PathType::Profiles => "profiles",
        }
    }

    /// Gives the directory of a package, creating it when it is not there.
    ///
    /// # Arguments
    /// * `base_path` - the root directory of the store
    /// * `package_name` - the name of the package
    ///
    /// # Returns
    /// The package's directory, or an error when the name is not a plain directory name or the
    /// directory could not be created.
    pub fn package_base_path(&self, base_path: &Path, package_name: &str) -> PathResult {
        check_directory_name(package_name)?;
        let path = base_path.join(self.dir_name()).join(package_name);
        std::fs::create_dir_all(&path)?;
        Ok(path)
    }

    /// Gives the directory of a version of a package, creating the package's directory when it
    /// is not there. The version's directory itself is not created.
    ///
    /// # Arguments
    /// * `base_path` - the root directory of the store
    /// * `package_name` - the name of the package
    /// * `version` - the version of the package
    ///
    /// # Returns
    /// The version's directory, or an error when a name is not a plain directory name or the
    /// package's directory could not be created.
    pub fn package_path(&self, base_path: &Path, package_name: &str, version: &str) -> PathResult {
        check_directory_name(version)?;
        Ok(self
            .package_base_path(base_path, package_name)?
            .join(version))
    }
}

/// Checks that a package name or version is safe to use as the name of one directory.
///
/// A name with a separator, a `..` or a drive prefix would point outside the directory it is
/// joined to.
///
/// # Arguments
/// * `name` - the package name or version to check
///
/// # Returns
/// Nothing, or an error when the name is empty or is not a single plain directory name.
pub fn check_directory_name(name: &str) -> Result<(), std::io::Error> {
    let mut components = Path::new(name).components();
    let single_plain_name = matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(part)), None) if part == name
    );
    if single_plain_name && !name.contains(['/', '\\']) {
        return Ok(());
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!("`{name}` cannot be used as a directory name in the store"),
    ))
}
