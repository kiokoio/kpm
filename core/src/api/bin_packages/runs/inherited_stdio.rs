//! Runs a binary in the local store with the input and output of the process that runs it.
//!
//! The binary reads the same standard input and writes to the same standard output and standard
//! error as the caller, so what it prints goes straight to the caller's terminal, or to wherever
//! the caller's own output was sent. Nothing passes through KPM on the way.
use super::super::yield_path::yield_path_core;
use crate::local_store::dirs::PackageManagerStore;
use std::ffi::OsStr;
use std::io::{Error, stderr, stdin, stdout};
#[cfg(unix)]
use std::os::fd::AsFd;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

/// Runs a package's binary with the caller's input and output, and waits for it to finish.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to run, or `None` for the latest local version
/// * `args` - the arguments to give the binary
pub fn run_inherited_stdio<I, S>(
    package: &str,
    version: Option<&str>,
    args: I,
) -> Result<ExitStatus, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let store = PackageManagerStore::new()?;
    run_inherited_stdio_core(&store, package, version, args)
}

/// Runs a package's binary from a store given to it, so a test can use a store of its own. The
/// binary failing is not an error here: how it finished is in the exit status given back.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to run, or `None` for the latest local version
/// * `args` - the arguments to give the binary
pub fn run_inherited_stdio_core<I, S>(
    store: &PackageManagerStore,
    package: &str,
    version: Option<&str>,
    args: I,
) -> Result<ExitStatus, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_path_inherited_stdio_core(&yield_path_core(store, package, version)?, args)
}

/// Runs the executable at a path with the caller's input and output, and waits for it to
/// finish. Failing is not an error here: how it finished is in the exit status given back.
///
/// # Arguments
/// * `executable` - the path of the file to run
/// * `args` - the arguments to give the executable
pub fn run_path_inherited_stdio_core<I, S>(executable: &Path, args: I) -> Result<ExitStatus, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    Command::new(executable)
        .args(args)
        .stdin(inherited_stdio_core(stdin()))
        .stdout(inherited_stdio_core(stdout()))
        .stderr(inherited_stdio_core(stderr()))
        .status()
}

/// Gives a binary one of the caller's standard streams.
///
/// Plain inheriting is not enough when the caller is a host such as Node, which marks its own
/// standard streams to be closed in any program it did not start itself: the binary would run
/// with no input and nowhere to print. Handing over a copy of the stream gets round the mark.
///
/// # Arguments
/// * `stream` - the caller's standard input, output or error
#[cfg(unix)]
pub fn inherited_stdio_core(stream: impl AsFd) -> Stdio {
    match stream.as_fd().try_clone_to_owned() {
        Ok(copy) => Stdio::from(copy),
        // a stream the caller has closed cannot be copied, and inheriting it gives the binary
        // the same closed stream
        Err(_) => Stdio::inherit(),
    }
}

/// Gives a binary one of the caller's standard streams.
///
/// # Arguments
/// * `stream` - the caller's standard input, output or error
#[cfg(not(unix))]
pub fn inherited_stdio_core<T>(_stream: T) -> Stdio {
    Stdio::inherit()
}

// MARK:- Tests

// the binaries of these tests are shell scripts
#[cfg(all(test, unix))]
mod tests {

    use super::*;
    use crate::test_utils::bin_packages::{binary_name, store_with_binaries};
    use std::fs::{Permissions, read_to_string, remove_dir_all, set_permissions, write};
    use std::io::ErrorKind;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// A store holding a version of `kioko-compiler` for each version and script given, the
    /// script being what runs as the binary, and the path of a file the scripts can write to.
    /// A script writes to the file in place of printing, since what it prints goes to the
    /// output of the tests.
    fn setup(test_name: &str, scripts: &[(&str, &str)]) -> (PackageManagerStore, PathBuf) {
        let packages: Vec<(&str, &str)> = scripts
            .iter()
            .map(|(version, _)| ("kioko-compiler", *version))
            .collect();
        let store = store_with_binaries(test_name, &packages);
        for (version, script) in scripts {
            let binary = store
                .base_path
                .join("bin/kioko-compiler")
                .join(version)
                .join(binary_name("kioko-compiler"));
            write(&binary, format!("#!/bin/sh\n{script}\n")).expect("should write");
            set_permissions(&binary, Permissions::from_mode(0o755)).expect("should set");
        }
        let output = store.base_path.join("output");
        (store, output)
    }

    #[test]
    fn test_run_gives_the_binary_its_arguments() {
        let (store, output) = setup(
            "bin-run-args",
            &[("v0.1.2", r#"printf '%s\n' "$@" > "$1""#)],
        );
        let args = [
            output.to_str().expect("a path that is text"),
            "--check",
            "a b",
        ];

        let status = run_inherited_stdio_core(&store, "kioko-compiler", Some("v0.1.2"), args)
            .expect("should run");

        assert!(status.success());
        let written = read_to_string(&output).expect("should read");
        assert_eq!(written, format!("{}\n--check\na b\n", output.display()));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_run_without_a_version_runs_the_latest() {
        let (store, output) = setup(
            "bin-run-latest",
            &[
                ("v0.9.0", r#"echo v0.9.0 > "$1""#),
                ("v0.10.0", r#"echo v0.10.0 > "$1""#),
            ],
        );

        run_inherited_stdio_core(&store, "kioko-compiler", None, [&output]).expect("should run");

        assert_eq!(read_to_string(&output).expect("should read"), "v0.10.0\n");
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_run_gives_back_how_the_binary_finished() {
        let (store, _output) = setup("bin-run-exit", &[("v0.1.2", "exit 7")]);

        let status = run_inherited_stdio_core(&store, "kioko-compiler", None, [] as [&str; 0])
            .expect("should run");

        assert_eq!(status.code(), Some(7));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[test]
    fn test_run_of_a_version_that_is_not_here_runs_nothing() {
        let (store, output) = setup("bin-run-missing", &[("v0.1.2", r#"echo ran > "$1""#)]);

        let error = run_inherited_stdio_core(&store, "kioko-compiler", Some("v9.9.9"), [&output])
            .expect_err("should not find the version");

        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert!(!output.exists());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
