//! The package manager for binaries
//!
//! # Interface
//! - list available remote
//! - list available local
//! - download one
//! - download all available
//! - yield local path
//!
pub mod api;
mod auth;
pub mod local_store;
pub mod models;
mod pull;
mod push;

#[cfg(test)]
mod test_utils;
