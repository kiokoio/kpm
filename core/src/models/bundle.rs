//! The manifest of a bundle, a directory of files pulled from the registry as one package.
//!
//! ```json
//! {
//!   "files": [
//!     { "name": "main.cad", "path": "main.cad" },
//!     { "name": "wing.cad", "path": "wing/wing.cad" }
//!   ]
//! }
//! ```
use super::error::ModelError;
use crate::local_store::paths::check_directory_name;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The name of the file holding a bundle's manifest, at the top of the bundle's directory.
pub static MANIFEST_FILE_NAME: &str = "manifest.json";

/// What a bundle holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct BundleManifest {
    /// The files in the bundle, not counting the manifest itself.
    pub files: Vec<BundleFile>,
}

/// One file in a bundle.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct BundleFile {
    /// The name of the file. Two files in different directories can share one.
    pub name: String,
    /// The path of the file from the bundle's directory, its file name included, with `/`
    /// between directories on every operating system.
    pub path: String,
}

impl BundleManifest {
    /// Reads the manifest of a bundle and checks that the bundle holds every file in it.
    ///
    /// # Arguments
    /// * `bundle_dir` - the directory of the bundle
    ///
    /// # Returns
    /// The manifest, or an error when it is missing or malformed, or when a file it lists has
    /// a path that leaves the bundle or is not there.
    pub fn read(bundle_dir: &Path) -> Result<Self, ModelError> {
        let contents = std::fs::read(bundle_dir.join(MANIFEST_FILE_NAME)).map_err(|error| {
            ModelError::Bundle(format!(
                "could not read the bundle's `{MANIFEST_FILE_NAME}`: {error}"
            ))
        })?;
        let manifest: Self = serde_json::from_slice(&contents).map_err(|error| {
            ModelError::Bundle(format!(
                "the bundle's `{MANIFEST_FILE_NAME}` is malformed: {error}"
            ))
        })?;
        for file in &manifest.files {
            file.check(bundle_dir)?;
        }
        Ok(manifest)
    }
}

impl BundleFile {
    /// Checks that the file's path stays inside the bundle and that the file is there.
    ///
    /// # Arguments
    /// * `bundle_dir` - the directory of the bundle
    ///
    /// # Returns
    /// Nothing, or an error saying what is wrong with the file.
    fn check(&self, bundle_dir: &Path) -> Result<(), ModelError> {
        let Self { name, path } = self;
        if path
            .split('/')
            .any(|part| check_directory_name(part).is_err())
        {
            return Err(ModelError::Bundle(format!(
                "the path `{path}` of `{name}` is not a plain path inside the bundle"
            )));
        }
        if !bundle_dir.join(path).is_file() {
            return Err(ModelError::Bundle(format!(
                "the bundle has no file at `{path}`, where its manifest puts `{name}`"
            )));
        }
        Ok(())
    }
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::store::temp_store;
    use std::fs::{create_dir_all, remove_dir_all, write};
    use std::path::PathBuf;

    /// A bundle directory of its own holding `wing/mod.cad` and the manifest given.
    fn setup(test_name: &str, manifest: &str) -> PathBuf {
        let directory = temp_store(test_name).base_path;
        create_dir_all(directory.join("wing")).expect("should create");
        write(directory.join("wing/mod.cad"), "wing").expect("should write");
        write(directory.join(MANIFEST_FILE_NAME), manifest).expect("should write");
        directory
    }

    #[test]
    fn test_read_gives_the_files_listed() {
        let directory = setup(
            "bundle-read",
            r#"{"files": [{"name": "mod.cad", "path": "wing/mod.cad"}]}"#,
        );

        let manifest = BundleManifest::read(&directory).expect("should read");

        assert_eq!(
            manifest.files,
            vec![BundleFile {
                name: "mod.cad".into(),
                path: "wing/mod.cad".into(),
            }]
        );
        remove_dir_all(directory).expect("should clean up");
    }

    #[test]
    fn test_read_rejects_paths_that_leave_the_bundle() {
        for path in ["", "../up", "wing/../../up", "/root", "wing//mod.cad", "."] {
            let directory = setup(
                "bundle-read-leaves",
                &format!(r#"{{"files": [{{"name": "mod.cad", "path": "{path}"}}]}}"#),
            );

            let ModelError::Bundle(message) =
                BundleManifest::read(&directory).expect_err("should reject the path")
            else {
                panic!("expected a bundle error");
            };

            assert!(message.contains("not a plain path"), "{path}: {message}");
            remove_dir_all(directory).expect("should clean up");
        }
    }

    #[test]
    fn test_read_rejects_a_file_that_is_not_there() {
        // a directory at the path is not the file either
        for path in ["tail/mod.cad", "wing"] {
            let directory = setup(
                "bundle-read-absent",
                &format!(r#"{{"files": [{{"name": "mod.cad", "path": "{path}"}}]}}"#),
            );

            let ModelError::Bundle(message) =
                BundleManifest::read(&directory).expect_err("should miss the file")
            else {
                panic!("expected a bundle error");
            };

            assert!(message.contains("has no file at"), "{path}: {message}");
            remove_dir_all(directory).expect("should clean up");
        }
    }

    #[test]
    fn test_read_rejects_a_malformed_manifest() {
        for manifest in ["", "[]", r#"{"files": [{"name": "mod.cad"}]}"#] {
            let directory = setup("bundle-read-malformed", manifest);

            let ModelError::Bundle(message) =
                BundleManifest::read(&directory).expect_err("should not parse")
            else {
                panic!("expected a bundle error");
            };

            assert!(message.contains("is malformed"), "{manifest}: {message}");
            remove_dir_all(directory).expect("should clean up");
        }
    }
}
