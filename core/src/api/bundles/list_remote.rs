//! Lists the packages a registry holds.
//!
//! The registry does not say whether a package is a bundle or a binary, so these are the
//! functions binary packages use, and a repository holding both lists both.
pub use crate::api::bin_packages::list_remote::{
    blocking_list_remote_packages, blocking_list_remote_packages_core, list_remote_packages,
    list_remote_packages_core,
};
