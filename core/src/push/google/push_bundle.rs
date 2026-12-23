//! Pushes a directory of files to the registry as a bundle, the way `pull_bundle` names it.
//!
//! A `manifest.json` at the top of the directory says which files are pushed. A directory
//! without one is pushed whole, with a manifest made for it.
use super::archive::TarGz;
use super::upload::{PushError, PushTarget, push_archive};
use crate::{
    local_store::paths::check_directory_name,
    models::{
        bundle::{BundleFile, BundleManifest, MANIFEST_FILE_NAME},
        error::ModelError,
    },
    pull::google::package_types::pull_bundle::bundle_file_name,
};
use std::fs::Metadata;
use std::io::{Error, ErrorKind};
use std::path::Path;

/// Pushes a directory as a version of a bundle. The directory itself is left as it is.
///
/// With a `manifest.json`, the files it lists are pushed and nothing else is. Without one,
/// every file is, except those that are hidden or in a hidden directory (`.git`, `.env`): what
/// is on the registry cannot be taken back by pushing again, so those have to be asked for with
/// a manifest.
///
/// # Arguments
/// * `target` - the version being pushed, and where to
/// * `directory` - the directory to push
///
/// # Returns
/// Nothing, or an error when the directory is not a bundle, the version is already on the
/// registry, or the upload failed.
pub async fn push_bundle(target: &PushTarget<'_>, directory: &Path) -> Result<(), PushError> {
    // names a pull could not use are not let onto the registry
    check_directory_name(target.package)?;
    check_directory_name(target.version)?;
    let file_name = bundle_file_name(target.package, target.version);
    push_archive(target, &file_name, bundle_archive(directory)?).await
}

/// Archives the files of a bundle with its manifest first.
///
/// # Arguments
/// * `directory` - the directory of the bundle
///
/// # Returns
/// The bytes of the archive, or an error when the directory is not a bundle.
fn bundle_archive(directory: &Path) -> Result<Vec<u8>, PushError> {
    if !directory.is_dir() {
        return Err(PushError::FileError(Error::new(
            ErrorKind::NotFound,
            format!("there is no directory at `{}`", directory.display()),
        )));
    }
    let manifest_path = directory.join(MANIFEST_FILE_NAME);
    let (manifest, manifest_contents) = if manifest_path.exists() {
        let manifest = BundleManifest::read(directory)?;
        (manifest, std::fs::read(&manifest_path)?)
    } else {
        let manifest = manifest_of(directory)?;
        let contents = serde_json::to_vec_pretty(&manifest).map_err(std::io::Error::from)?;
        (manifest, contents)
    };

    let mut archive = TarGz::new();
    archive.add(MANIFEST_FILE_NAME, &manifest_contents, false)?;
    for BundleFile { path, .. } in &manifest.files {
        let file = directory.join(path);
        let executable = is_executable(&file.metadata()?);
        archive.add(path, &std::fs::read(&file)?, executable)?;
    }
    Ok(archive.finish()?)
}

/// Makes the manifest of a directory that has none, listing every file that is not hidden.
///
/// # Arguments
/// * `directory` - the directory
///
/// # Returns
/// The manifest, or an error when there is nothing to list or a file cannot be listed.
fn manifest_of(directory: &Path) -> Result<BundleManifest, PushError> {
    let mut files = Vec::new();
    list_files(directory, "", &mut files)?;
    if files.is_empty() {
        return Err(PushError::Package(ModelError::Bundle(format!(
            "there are no files to push in `{}`",
            directory.display()
        ))));
    }
    Ok(BundleManifest { files })
}

/// Lists the files under a directory that are not hidden, in the order of their names so that
/// the same directory always gives the same archive.
///
/// # Arguments
/// * `directory` - the directory to list
/// * `prefix` - the path of the directory inside the bundle, empty or ending with a `/`
/// * `files` - where the files are added
///
/// # Returns
/// Nothing, or an error when a file cannot be part of a bundle.
fn list_files(
    directory: &Path,
    prefix: &str,
    files: &mut Vec<BundleFile>,
) -> Result<(), PushError> {
    let mut entries = std::fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().into_string().map_err(|name| {
            PushError::Package(ModelError::Bundle(format!(
                "the name of `{}` is not UTF-8",
                name.display()
            )))
        })?;
        if name.starts_with('.') {
            continue;
        }
        // a pull turns down a path it cannot use on every operating system
        check_directory_name(&name)?;
        let path = format!("{prefix}{name}");
        let is_link = entry.file_type()?.is_symlink();
        // follows a link, so what is pushed is the file it leads to
        let metadata = std::fs::metadata(entry.path())?;
        if metadata.is_file() {
            files.push(BundleFile { name, path });
        } else if metadata.is_dir() && !is_link {
            list_files(&entry.path(), &format!("{path}/"), files)?;
        } else {
            // a linked directory can lead back to one it is in
            return Err(PushError::Package(ModelError::Bundle(format!(
                "`{path}` is neither a file nor a directory, so it cannot be in a bundle"
            ))));
        }
    }
    Ok(())
}

/// Says whether a file can be run, so that it still can be once it is pulled.
///
/// # Arguments
/// * `metadata` - the metadata of the file
#[cfg(unix)]
fn is_executable(metadata: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

/// Says whether a file can be run. Windows keeps no such setting, so every file is taken to be.
///
/// # Arguments
/// * `metadata` - the metadata of the file
#[cfg(not(unix))]
fn is_executable(_metadata: &Metadata) -> bool {
    true
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bundles::pull_version::pull_version_core;
    use crate::local_store::dirs::PackageManagerStore;
    use crate::models::profile::Provider;
    use crate::test_utils::bundles::MANIFEST;
    use crate::test_utils::google_registry::StandInRegistry;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::{create_dir_all, read, remove_dir_all, write};
    use std::path::PathBuf;

    /// A store, and a directory in it holding the files given.
    fn setup(test_name: &str, files: &[(&str, &[u8])]) -> (PackageManagerStore, PathBuf) {
        let store = store_with_profiles(test_name, &["test"], Some("test"));
        let directory = store.base_path.join("to-push");
        create_dir_all(&directory).expect("should create");
        for (path, contents) in files {
            let file = directory.join(path);
            create_dir_all(file.parent().expect("a parent")).expect("should create");
            write(file, contents).expect("should write");
        }
        (store, directory)
    }

    /// Pushes a directory to a stand-in registry and pulls it back into the store.
    async fn push_and_pull(store: &PackageManagerStore, directory: &Path) -> PathBuf {
        let registry = StandInRegistry::start().await;
        let target = PushTarget {
            host: &registry.host,
            project: "something-123456",
            location: "europe-west2",
            repository: "test",
            package: "cad-templates",
            version: "v0.1.2",
            token: "token",
        };
        push_bundle(&target, directory).await.expect("should push");
        pull_version_core(
            store,
            Provider::Google,
            None,
            "cad-templates",
            "v0.1.2",
            &registry.host,
            "token",
        )
        .await
        .expect("should pull what was pushed")
    }

    #[tokio::test]
    async fn test_a_directory_without_a_manifest_is_pushed_with_one() {
        let (store, directory) = setup(
            "push-bundle",
            &[
                ("wing/mod.cad", b"a wing"),
                ("tail/mod.cad", b"a tail"),
                ("run", b"#!/bin/sh\n"),
                (".env", b"SECRET=1"),
                (".git/config", b"[core]"),
            ],
        );
        #[cfg(unix)]
        {
            use std::{fs, os::unix::fs::PermissionsExt};
            fs::set_permissions(directory.join("run"), fs::Permissions::from_mode(0o700))
                .expect("should set");
        }

        let pulled = push_and_pull(&store, &directory).await;

        let manifest = BundleManifest::read(&pulled).expect("should read the manifest");
        let paths: Vec<&str> = manifest
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        assert_eq!(paths, ["run", "tail/mod.cad", "wing/mod.cad"]);
        assert_eq!(manifest.files[1].name, "mod.cad");
        assert_eq!(
            read(pulled.join("tail/mod.cad")).expect("should read"),
            b"a tail"
        );
        assert!(!pulled.join(".env").exists());
        assert!(!pulled.join(".git").exists());
        assert!(!directory.join(MANIFEST_FILE_NAME).exists());
        for (path, executable) in [("run", true), ("wing/mod.cad", false)] {
            let metadata = pulled.join(path).metadata().expect("should stat");
            assert_eq!(is_executable(&metadata), executable || cfg!(not(unix)));
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_a_manifest_says_what_is_pushed() {
        let (store, directory) = setup(
            "push-bundle-manifest",
            &[
                (MANIFEST_FILE_NAME, MANIFEST),
                ("wing/mod.cad", b"a wing"),
                ("tail/mod.cad", b"a tail"),
                ("wing/wing.cad", b"a skin"),
                ("notes.txt", b"not listed"),
            ],
        );

        let pulled = push_and_pull(&store, &directory).await;

        let manifest = read(pulled.join(MANIFEST_FILE_NAME)).expect("should read");
        assert_eq!(manifest, MANIFEST);
        assert!(pulled.join("wing/wing.cad").exists());
        assert!(!pulled.join("notes.txt").exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_the_same_directory_gives_the_same_archive() {
        // a push that was cut short can only be finished with the archive it started with
        let (store, directory) = setup("push-bundle-same", &[("b", b"b"), ("a", b"a")]);
        let first = bundle_archive(&directory).expect("should archive");

        write(directory.join("a"), b"a").expect("should write");

        assert_eq!(bundle_archive(&directory).expect("should archive"), first);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_what_is_not_a_bundle_is_refused() {
        // an empty directory, a hidden file on its own, and a manifest listing absent files
        for (index, files) in [
            [].as_slice(),
            &[(".env", b"SECRET=1".as_slice())],
            &[(MANIFEST_FILE_NAME, MANIFEST)],
        ]
        .into_iter()
        .enumerate()
        {
            let (store, directory) = setup(&format!("push-bundle-refused-{index}"), files);

            let error = bundle_archive(&directory).expect_err("should be refused");
            assert!(matches!(error, PushError::Package(_)), "{error:?}");

            bundle_archive(&directory.join("nope")).expect_err("should not be there");
            remove_dir_all(&store.base_path).expect("should clean up");
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_a_linked_directory_is_refused() {
        let (store, directory) = setup("push-bundle-link", &[("a", b"a")]);
        std::os::unix::fs::symlink(&directory, directory.join("loop")).expect("should link");

        let error = bundle_archive(&directory).expect_err("should be refused");

        assert!(error.to_string().contains("`loop`"), "{error}");
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
