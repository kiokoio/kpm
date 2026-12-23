//! The C functions for binaries, in the local store and on a registry.
pub mod create;
pub mod delete;
pub mod list_local;
pub mod list_remote;
pub mod list_versions_local;
pub mod list_versions_remote;
pub mod pull_latest;
pub mod pull_version;
pub mod push_version;
pub mod runs;
pub mod yield_path;
