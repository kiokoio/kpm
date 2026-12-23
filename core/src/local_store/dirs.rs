//! Where the local store lives on each operating system.
//!
//! The store is one directory with a subdirectory per kind of artifact. Its location is a
//! directory taken from an environment variable plus a fixed path under it, so the store is
//! at `$STORE_BASE_ENV/STORE_RELATIVE_PATH` unless `STORE_PATH_ENV` names another place.
use super::PathResult;
use super::paths::PathType;
use std::{env, path::PathBuf};

/// Environment variable that, when set, holds the full path of the store and wins over the
/// default location.
pub static STORE_PATH_ENV: &str = "KPM_HOME";

/// Environment variable holding the directory the default location is under (macOS).
#[cfg(target_os = "macos")]
pub static STORE_BASE_ENV: &str = "HOME";

/// The store, relative to `STORE_BASE_ENV` (macOS).
#[cfg(target_os = "macos")]
pub static STORE_RELATIVE_PATH: &str = "Library/Application Support/kpm";

/// Environment variable holding the directory the default location is under (Windows).
#[cfg(windows)]
pub static STORE_BASE_ENV: &str = "LOCALAPPDATA";

/// The store, relative to `STORE_BASE_ENV` (Windows).
#[cfg(windows)]
pub static STORE_RELATIVE_PATH: &str = "kpm";

/// Environment variable holding the directory the default location is under (Linux and any
/// other Unix).
#[cfg(not(any(target_os = "macos", windows)))]
pub static STORE_BASE_ENV: &str = "HOME";

/// The store, relative to `STORE_BASE_ENV` (Linux and any other Unix).
#[cfg(not(any(target_os = "macos", windows)))]
pub static STORE_RELATIVE_PATH: &str = ".local/share/kpm";

/// What constructing the store gives: the handle, or the error of reading the environment or
/// creating the directories.
pub type ConstructorResult = Result<PackageManagerStore, std::io::Error>;

/// The handle for the file store for the package manager.
#[derive(Debug, Clone)]
pub struct PackageManagerStore {
    /// The path to the base where we store
    pub base_path: PathBuf,
}

impl PackageManagerStore {
    /// Opens the store, creating its directories if the store does not exist yet.
    ///
    /// The store is at `STORE_PATH_ENV` when that is set, else at
    /// `$STORE_BASE_ENV/STORE_RELATIVE_PATH`.
    ///
    /// # Returns
    /// The handle, or an error when neither environment variable is set or the directories
    /// could not be created.
    pub fn new() -> ConstructorResult {
        // get the env
        if let Some(env_path) = env::var_os(STORE_PATH_ENV) {
            let base_path = PathBuf::from(env_path);
            let instance = Self { base_path };
            return Ok(instance);
        }
        // define the base path
        let base = env::var_os(STORE_BASE_ENV).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("neither {STORE_PATH_ENV} nor {STORE_BASE_ENV} is set"),
            )
        })?;
        let base_path = PathBuf::from(base).join(STORE_RELATIVE_PATH);
        let instance = Self { base_path };
        Ok(instance)
    }

    pub fn package_base_path(&self, path_type: PathType, package_name: &str) -> PathResult {
        let path = path_type.package_base_path(&self.base_path, package_name)?;
        std::fs::create_dir_all(&path)?;
        Ok(path)
    }

    pub fn package_path(
        &self,
        path_type: PathType,
        package_name: &str,
        version: &str,
    ) -> PathResult {
        let path = path_type.package_path(&self.base_path, package_name, version)?;
        std::fs::create_dir_all(&path)?;
        Ok(path)
    }
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::store::temp_store;
    use std::fs::remove_dir_all;

    /// Every path type beside the name of its directory in the store.
    fn path_types() -> [(PathType, &'static str); 4] {
        [
            (PathType::Bins, "bin"),
            (PathType::Bundles, "bundle"),
            (PathType::Libs, "lib"),
            (PathType::Profiles, "profiles"),
        ]
    }

    #[test]
    fn test_package_base_path_creates_the_directory() {
        let store = temp_store("base-creates");

        for (path_type, directory) in path_types() {
            let path = store
                .package_base_path(path_type, "kioko-compiler")
                .expect("should give the path");

            assert_eq!(path, store.base_path.join(directory).join("kioko-compiler"));
            assert!(path.is_dir());
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_package_base_path_twice_gives_the_same_directory() {
        let store = temp_store("base-twice");

        let first = store
            .package_base_path(PathType::Libs, "kioko-compiler")
            .expect("should give the path");
        let second = store
            .package_base_path(PathType::Libs, "kioko-compiler")
            .expect("should give the path again");

        assert_eq!(first, second);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_package_base_path_keeps_packages_apart() {
        let store = temp_store("base-apart");

        let compiler = store
            .package_base_path(PathType::Libs, "kioko-compiler")
            .expect("should give the path");
        let other = store
            .package_base_path(PathType::Libs, "other")
            .expect("should give the path");

        assert_ne!(compiler, other);
        assert!(compiler.is_dir());
        assert!(other.is_dir());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_package_path_is_the_version_under_the_package() {
        let store = temp_store("version-path");

        for (path_type, directory) in path_types() {
            let path = store
                .package_path(path_type, "kioko-compiler", "v0.1.2")
                .expect("should give the path");

            let package_dir = store.base_path.join(directory).join("kioko-compiler");
            assert_eq!(path, package_dir.join("v0.1.2"));
            assert!(package_dir.is_dir());
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_package_paths_of_different_types_differ() {
        let store = temp_store("types-differ");

        let bin = store
            .package_path(PathType::Bins, "kioko-compiler", "v0.1.2")
            .expect("should give the path");
        let libs = store
            .package_path(PathType::Libs, "kioko-compiler", "v0.1.2")
            .expect("should give the path");

        assert_ne!(bin, libs);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_package_paths_reject_names_that_leave_the_store() {
        let store = temp_store("rejects-names");
        let bad_names = ["", ".", "..", "../up", "a/b", "a\\b", "/root", "a/"];

        for bad in bad_names {
            let as_version = store.package_path(PathType::Bins, "kioko-compiler", bad);
            let as_package = store.package_path(PathType::Libs, bad, "v0.1.2");
            let as_base_package = store.package_base_path(PathType::Profiles, bad);

            for outcome in [as_version, as_package, as_base_package] {
                let error = outcome.expect_err("should reject the name");
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput, "{bad}");
            }
        }
        // a rejected name leaves nothing behind
        assert!(!store.base_path.exists());
    }

    #[test]
    fn test_package_paths_accept_dots_and_hyphens_inside_a_name() {
        let store = temp_store("accepts-names");

        let path = store
            .package_path(PathType::Bins, "kioko-compiler", "v0.2.0-rc.1")
            .expect("should give the path");

        assert!(path.ends_with("kioko-compiler/v0.2.0-rc.1"));
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
