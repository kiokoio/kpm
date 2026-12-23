//! C interface for listing the versions of a bundle a registry holds.
//!
//! The registry lists the versions of every package the same way, so these are the functions
//! binaries use, as they are in the core.
pub use crate::api::bin_packages::list_versions_remote::{
    kpm_blocking_list_remote_versions, kpm_blocking_list_remote_versions_core,
};
