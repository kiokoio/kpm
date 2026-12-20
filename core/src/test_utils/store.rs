//! Stores for tests.
use crate::local_store::dirs::PackageManagerStore;
use std::env::temp_dir;
use std::fs::remove_dir_all;
use std::process;

/// Gives a store on its own temporary directory, so tests running at once never share one.
/// Anything a previous run left there is removed first.
///
/// # Arguments
/// * `name` - a name no other test uses
///
/// # Returns
/// The store. Nothing is created until a path is asked for.
pub fn temp_store(name: &str) -> PackageManagerStore {
    let base_path = temp_dir().join(format!("kpm-test-{}-{name}", process::id()));
    let _ = remove_dir_all(&base_path);
    PackageManagerStore { base_path }
}
