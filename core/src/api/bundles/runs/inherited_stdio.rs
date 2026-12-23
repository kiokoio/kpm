//! Runs a file of a bundle in the local store with the input and output of the process that runs
//! it.
//!
//! A bundle can hold more than one executable, so the caller names the one to run. It has to be
//! marked as executable in the bundle's archive.
use super::super::yield_path::yield_path_core;
use crate::{
    api::bin_packages::runs::inherited_stdio::run_path_inherited_stdio_core,
    local_store::dirs::PackageManagerStore,
};
use std::ffi::OsStr;
use std::io::Error;
use std::process::ExitStatus;

/// Runs a file of a bundle with the caller's input and output, and waits for it to finish.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to run, or `None` for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `args` - the arguments to give the file
pub fn run_inherited_stdio<I, S>(
    package: &str,
    version: Option<&str>,
    file_name: &str,
    args: I,
) -> Result<ExitStatus, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let store = PackageManagerStore::new()?;
    run_inherited_stdio_core(&store, package, version, file_name, args)
}

/// Runs a file of a bundle from a store given to it, so a test can use a store of its own. The
/// file failing is not an error here: how it finished is in the exit status given back.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to run, or `None` for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `args` - the arguments to give the file
pub fn run_inherited_stdio_core<I, S>(
    store: &PackageManagerStore,
    package: &str,
    version: Option<&str>,
    file_name: &str,
    args: I,
) -> Result<ExitStatus, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_path_inherited_stdio_core(&yield_path_core(store, package, version, file_name)?, args)
}

// MARK:- Tests

// the executables of this test are shell scripts
#[cfg(all(test, unix))]
mod tests {

    use super::*;
    use crate::test_utils::bundles::store_with_bundles;
    use std::fs::{Permissions, read_to_string, remove_dir_all, set_permissions, write};
    use std::os::unix::fs::PermissionsExt;

    /// Running shares its logic with binaries and finding the file with `yield_path`, which are
    /// tested there. What is left to test is that the file named is the one that runs.
    #[test]
    fn test_run_runs_the_file_named() {
        let store = store_with_bundles("bundle-run", &[("tools", "v0.1.2")]);
        let output = store.base_path.join("output");
        for (path, exit_code) in [("wing/mod.cad", 3), ("tail/mod.cad", 4)] {
            let script = store.base_path.join("bundle/tools/v0.1.2").join(path);
            write(
                &script,
                format!("#!/bin/sh\necho {path} > \"$1\"\nexit {exit_code}\n"),
            )
            .expect("should write");
            set_permissions(&script, Permissions::from_mode(0o755)).expect("should set");
        }

        let status = run_inherited_stdio_core(&store, "tools", None, "tail/mod.cad", [&output])
            .expect("should run");

        assert_eq!(status.code(), Some(4));
        assert_eq!(
            read_to_string(&output).expect("should read"),
            "tail/mod.cad\n"
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
