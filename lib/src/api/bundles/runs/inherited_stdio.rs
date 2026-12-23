//! C interface for running a file of a bundle with the caller's input and output.
use crate::api::bin_packages::runs::inherited_stdio::give_exit_code;
use crate::ffi::errors::guard;
use crate::ffi::strings::{optional_str, required_str, str_array};
use crate::store::{KpmStore, store_ref};
use kpm_core::api::bundles::runs::inherited_stdio::{
    run_inherited_stdio, run_inherited_stdio_core,
};
use std::ffi::c_char;

/// Runs a file of a bundle from the default store with the caller's standard input, output
/// and error, and waits for it to finish. The file failing is not an error of this call:
/// how it finished is in `out_exit_code`.
///
/// # Arguments
/// * `package` - the name of the bundle
/// * `version` - the version to run, or null for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `args` - the arguments to give the file, which may be null when `args_len` is 0
/// * `args_len` - how many arguments there are
/// * `out_exit_code` - where the file's exit code is written, or -1 when it was stopped
///   by a signal
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_run_bundle_inherited_stdio(
    package: *const c_char,
    version: *const c_char,
    file_name: *const c_char,
    args: *const *const c_char,
    args_len: usize,
    out_exit_code: *mut i32,
) -> i32 {
    guard(|| unsafe {
        give_exit_code(out_exit_code, || {
            let package = required_str(package, "package")?;
            let version = optional_str(version, "version")?;
            let file_name = required_str(file_name, "file_name")?;
            let args = str_array(args, args_len, "args")?;
            Ok(run_inherited_stdio(package, version, file_name, args)?)
        })
    })
}

/// Runs a file of a bundle from a store given to it.
///
/// # Arguments
/// * `store` - the store the bundle is in
/// * `package` - the name of the bundle
/// * `version` - the version to run, or null for the latest local version
/// * `file_name` - the name of the file in the manifest, or its path in the manifest when
///   more than one file has the name
/// * `args` - the arguments to give the file, which may be null when `args_len` is 0
/// * `args_len` - how many arguments there are
/// * `out_exit_code` - where the file's exit code is written, or -1 when it was stopped
///   by a signal
///
/// # Safety
/// Every pointer must be null or valid for what `include/kpm.h` says of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_run_bundle_inherited_stdio_core(
    store: *const KpmStore,
    package: *const c_char,
    version: *const c_char,
    file_name: *const c_char,
    args: *const *const c_char,
    args_len: usize,
    out_exit_code: *mut i32,
) -> i32 {
    guard(|| unsafe {
        give_exit_code(out_exit_code, || {
            let store = store_ref(store)?;
            let package = required_str(package, "package")?;
            let version = optional_str(version, "version")?;
            let file_name = required_str(file_name, "file_name")?;
            let args = str_array(args, args_len, "args")?;
            Ok(run_inherited_stdio_core(
                store, package, version, file_name, args,
            )?)
        })
    })
}

// MARK:- Tests

// the executables of this test are shell scripts
#[cfg(all(test, unix))]
mod tests {

    use super::*;
    use crate::ffi::errors::KPM_OK;
    use crate::test_utils::{TestStore, add_bundle, c, last_error};
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn test_run_runs_the_file_named_with_its_arguments() {
        let store = TestStore::new("bundle-run");
        let directory = add_bundle(&store, "v0.1.2");
        for (path, code) in [("a/convert", 3), ("b/convert", 4)] {
            let script = directory.join(path);
            // written to a file, since what it prints goes to the output of the tests
            let contents = format!("#!/bin/sh\necho {path} $2 > \"$1\"\nexit {code}\n");
            std::fs::write(&script, contents).expect("should write");
            std::fs::set_permissions(&script, Permissions::from_mode(0o755)).expect("should set");
        }
        let output = store.path.join("output");
        let (first, second) = (c(output.to_str().expect("UTF-8")), c("model.txt"));
        let args = [first.as_ptr(), second.as_ptr()];
        let mut exit_code = 0;

        let status = unsafe {
            kpm_run_bundle_inherited_stdio_core(
                store.handle,
                c("tools").as_ptr(),
                std::ptr::null(),
                c("b/convert").as_ptr(),
                args.as_ptr(),
                args.len(),
                &mut exit_code,
            )
        };

        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(exit_code, 4);
        assert_eq!(
            std::fs::read_to_string(&output).expect("should read"),
            "b/convert model.txt\n"
        );
    }
}
