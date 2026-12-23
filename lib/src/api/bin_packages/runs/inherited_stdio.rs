//! C interface for running a binary with the caller's input and output.
use crate::ffi::errors::{FfiError, guard};
use crate::ffi::strings::{optional_str, required_str, str_array};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bin_packages::runs::inherited_stdio::{
    run_inherited_stdio, run_inherited_stdio_core,
};
use std::ffi::c_char;
use std::process::ExitStatus;

/// Runs a package's binary from the default store with the caller's standard input, output
/// and error, and waits for it to finish. The binary failing is not an error of this call:
/// how it finished is in `out_exit_code`.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version to run, or null for the latest local version
/// * `args` - the arguments to give the binary, which may be null when `args_len` is 0
/// * `args_len` - how many arguments there are
/// * `out_exit_code` - where the binary's exit code is written, or -1 when it was stopped
///   by a signal
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_run_inherited_stdio(
    package: *const c_char,
    version: *const c_char,
    args: *const *const c_char,
    args_len: usize,
    out_exit_code: *mut i32,
) -> i32 {
    guard(|| unsafe {
        give_exit_code(out_exit_code, || {
            let package = required_str(package, "package")?;
            let version = optional_str(version, "version")?;
            let args = str_array(args, args_len, "args")?;
            Ok(run_inherited_stdio(package, version, args)?)
        })
    })
}

/// Runs a package's binary from a store given to it.
///
/// # Arguments
/// * `store` - the store the package is in
/// * `package` - the name of the package
/// * `version` - the version to run, or null for the latest local version
/// * `args` - the arguments to give the binary, which may be null when `args_len` is 0
/// * `args_len` - how many arguments there are
/// * `out_exit_code` - where the binary's exit code is written, or -1 when it was stopped
///   by a signal
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_run_inherited_stdio_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
    args: *const *const c_char,
    args_len: usize,
    out_exit_code: *mut i32,
) -> i32 {
    guard(|| unsafe {
        give_exit_code(out_exit_code, || {
            let store = store_ref(store)?;
            let package = required_str(package, "package")?;
            let version = optional_str(version, "version")?;
            let args = str_array(args, args_len, "args")?;
            Ok(run_inherited_stdio_core(store, package, version, args)?)
        })
    })
}

/// Sets the place C gave for the exit code to -1, runs the binary, and writes how it finished.
///
/// # Safety
/// `out_exit_code` must be null or point at an `int32_t` that can be written until the call
/// returns.
pub(crate) unsafe fn give_exit_code(
    out_exit_code: *mut i32,
    run: impl FnOnce() -> Result<ExitStatus, FfiError>,
) -> Result<(), FfiError> {
    if out_exit_code.is_null() {
        return Err(FfiError::invalid_argument("`out_exit_code` is null".into()));
    }
    unsafe { *out_exit_code = -1 };
    let status = run()?;
    // a binary stopped by a signal has no code
    unsafe { *out_exit_code = status.code().unwrap_or(-1) };
    Ok(())
}

// MARK:- Tests

// the binaries of these tests are shell scripts
#[cfg(all(test, unix))]
mod tests {

    use super::*;
    use crate::ffi::errors::{KPM_ERROR_INVALID_ARGUMENT, KPM_ERROR_NOT_FOUND, KPM_OK};
    use crate::test_utils::{TestStore, c, last_error};
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    /// A store whose `kioko-compiler` v0.1.2 is the shell script given. A script writes to a
    /// file in place of printing, since what it prints goes to the output of the tests.
    fn setup(test_name: &str, script: &str) -> TestStore {
        let store = TestStore::new(test_name);
        let directory = store.path.join("bin/kioko-compiler/v0.1.2");
        std::fs::create_dir_all(&directory).expect("should create");
        let binary = directory.join("kioko-compiler");
        std::fs::write(&binary, format!("#!/bin/sh\n{script}\n")).expect("should write");
        std::fs::set_permissions(&binary, Permissions::from_mode(0o755)).expect("should set");
        store
    }

    #[test]
    fn test_run_gives_the_binary_its_arguments_and_its_exit_code_back() {
        let store = setup("bin-run", r#"printf '%s\n' "$@" > "$1"; exit 7"#);
        let output = store.path.join("output");
        let (first, second) = (c(output.to_str().expect("UTF-8")), c("a b"));
        let args = [first.as_ptr(), second.as_ptr()];
        let mut exit_code = 0;

        let status = unsafe {
            kpm_run_inherited_stdio_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                std::ptr::null(),
                args.as_ptr(),
                args.len(),
                &mut exit_code,
            )
        };

        // the call worked, and the binary's own failure is in the exit code
        assert_eq!(status, KPM_OK);
        assert_eq!(exit_code, 7);
        assert_eq!(
            std::fs::read_to_string(&output).expect("should read"),
            format!("{}\na b\n", output.display())
        );
    }

    #[test]
    fn test_run_with_no_arguments_takes_a_null_array() {
        let store = setup("bin-run-no-args", "exit 0");
        let mut exit_code = -5;

        let status = unsafe {
            kpm_run_inherited_stdio_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                c("v0.1.2").as_ptr(),
                std::ptr::null(),
                0,
                &mut exit_code,
            )
        };

        assert_eq!(status, KPM_OK);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_of_a_package_that_is_not_there_runs_nothing() {
        let store = TestStore::new("bin-run-missing");
        let mut exit_code = 0;

        let status = unsafe {
            kpm_run_inherited_stdio_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut exit_code,
            )
        };

        assert_eq!(status, KPM_ERROR_NOT_FOUND);
        assert_eq!(exit_code, -1);
    }

    #[test]
    fn test_run_with_a_null_array_and_a_length_is_an_invalid_argument() {
        let store = setup("bin-run-bad-args", "exit 0");
        let mut exit_code = 0;

        let status = unsafe {
            kpm_run_inherited_stdio_core(
                store.handle,
                c("kioko-compiler").as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                2,
                &mut exit_code,
            )
        };

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`args` is null but its length is 2");
    }
}
