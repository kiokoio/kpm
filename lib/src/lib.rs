//! The C interface of kpm, built as a dynamic library.
//!
//! `api` mirrors the layout of `kpm_core::api`: one file per function, holding the C function
//! for it and the one for its `_core` twin, which takes a store. Everything a C caller needs
//! to know is in `include/kpm.h`, which is written by hand and has to change with this crate;
//! `tests/header.rs` fails when the two name different functions.
//!
//! # Conventions
//! - Every function returns a status: `KPM_OK` (0) or one of the error codes in `ffi::errors`.
//!   After an error, `kpm_last_error_message` gives the message.
//! - Text comes in as NUL-terminated UTF-8. Text going out is allocated here and given back
//!   with `kpm_string_free` or `kpm_string_list_free`.
//! - A panic never crosses into C: it is caught and reported as `KPM_ERROR_PANIC`.
pub mod api;
pub mod ffi;
pub mod store;

#[cfg(test)]
mod test_utils;
