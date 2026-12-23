//! C interface for listing the packages a registry holds.
//!
//! The registry does not say whether a package is a bundle or a binary, so these are the
//! functions binaries use, as they are in the core.
pub use crate::api::bin_packages::list_remote::{
    kpm_blocking_list_remote_packages, kpm_blocking_list_remote_packages_core,
};
