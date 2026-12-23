//! The routes of the command line, one directory per section.
pub mod bin_packages;
pub mod bundles;
pub mod profiles;

use std::error::Error;

/// What every route gives back: nothing, or the error to print.
pub type CliResult = Result<(), Box<dyn Error>>;
