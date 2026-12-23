//! Lists the versions of a bundle a registry holds.
//!
//! The registry lists the versions of every package the same way, so these are the functions
//! binary packages use.
pub use crate::api::bin_packages::list_versions_remote::{
    blocking_list_remote_versions, blocking_list_remote_versions_core, list_remote_versions,
    list_remote_versions_core,
};
