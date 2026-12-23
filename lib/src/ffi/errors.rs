//! The statuses the C functions return, and the message of the last error.
use kpm_core::models::error::RegistryError;
use std::any::Any;
use std::cell::RefCell;
use std::ffi::{CString, c_char};
use std::io::ErrorKind;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The call did what it was asked.
pub const KPM_OK: i32 = 0;
/// An argument was null where it may not be, was not UTF-8, or was not a valid name.
pub const KPM_ERROR_INVALID_ARGUMENT: i32 = 1;
/// The profile, package, version or binary asked for is not there.
pub const KPM_ERROR_NOT_FOUND: i32 = 2;
/// The local store could not be read or written, or the binary could not be started.
pub const KPM_ERROR_IO: i32 = 3;
/// No credentials for the registry could be had.
pub const KPM_ERROR_CREDENTIALS: i32 = 4;
/// The registry could not be reached, or it refused the request.
pub const KPM_ERROR_REQUEST: i32 = 5;
/// A download does not match its checksum, or the checksum could not be read.
pub const KPM_ERROR_CHECKSUM: i32 = 6;
/// What was asked for cannot be had: this machine is not a supported target, or the
/// registry holds nothing to give, or what is being pushed cannot be packed.
pub const KPM_ERROR_UNSUPPORTED: i32 = 7;
/// What is being pushed is already on the registry, where a version never changes.
pub const KPM_ERROR_ALREADY_EXISTS: i32 = 8;
/// The library hit a bug. Nothing is known about how far the call got.
pub const KPM_ERROR_PANIC: i32 = 99;

thread_local! {
    /// The message of the last error on this thread, kept alive for the caller to read.
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

/// An error on its way to C: the status to return and the message to keep.
#[derive(Debug)]
pub struct FfiError {
    /// The status the C function returns.
    pub status: i32,
    /// The message `kpm_last_error_message` gives.
    pub message: String,
}

impl FfiError {
    /// Builds the error of an argument the caller got wrong.
    ///
    /// # Arguments
    /// * `message` - what is wrong with the argument
    ///
    /// # Returns
    /// The error.
    pub fn invalid_argument(message: String) -> Self {
        Self {
            status: KPM_ERROR_INVALID_ARGUMENT,
            message,
        }
    }
}

impl From<std::io::Error> for FfiError {
    fn from(error: std::io::Error) -> Self {
        let status = match error.kind() {
            ErrorKind::NotFound => KPM_ERROR_NOT_FOUND,
            ErrorKind::InvalidInput => KPM_ERROR_INVALID_ARGUMENT,
            ErrorKind::Unsupported => KPM_ERROR_UNSUPPORTED,
            _ => KPM_ERROR_IO,
        };
        Self {
            status,
            message: error.to_string(),
        }
    }
}

impl From<RegistryError> for FfiError {
    fn from(error: RegistryError) -> Self {
        let message = error.to_string();
        let status = match error {
            RegistryError::Store(error) => return error.into(),
            RegistryError::Token(_) => KPM_ERROR_CREDENTIALS,
            RegistryError::Request(_) | RegistryError::Refused(_) => KPM_ERROR_REQUEST,
            RegistryError::AlreadyExists(_) => KPM_ERROR_ALREADY_EXISTS,
            RegistryError::Model(_) => KPM_ERROR_UNSUPPORTED,
            RegistryError::Checksum(_) => KPM_ERROR_CHECKSUM,
        };
        Self { status, message }
    }
}

/// Runs the body of a C function, turning what it gives back into a status. An error's message
/// is kept for `kpm_last_error_message`, and a panic is caught so it never crosses into C.
///
/// # Arguments
/// * `body` - the work of the C function
///
/// # Returns
/// `KPM_OK`, or the status of the error.
pub fn guard(body: impl FnOnce() -> Result<(), FfiError>) -> i32 {
    set_last_error(None);
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(())) => KPM_OK,
        Ok(Err(error)) => {
            set_last_error(Some(&error.message));
            error.status
        }
        Err(panic) => {
            set_last_error(Some(&format!("kpm hit a bug: {}", panic_message(&panic))));
            KPM_ERROR_PANIC
        }
    }
}

/// Keeps a message as the last error of this thread, or forgets the one kept.
///
/// # Arguments
/// * `message` - the message to keep, or `None` to forget
fn set_last_error(message: Option<&str>) {
    // a message cannot hold a NUL on its way to C, so any are swapped for spaces
    let message = message.and_then(|text| CString::new(text.replace('\0', " ")).ok());
    LAST_ERROR.with(|last| *last.borrow_mut() = message);
}

/// Reads the text a panic was raised with.
///
/// # Arguments
/// * `panic` - what `catch_unwind` caught
///
/// # Returns
/// The text, or a stand-in when the panic carried something else.
fn panic_message(panic: &Box<dyn Any + Send>) -> &str {
    if let Some(text) = panic.downcast_ref::<&str>() {
        text
    } else if let Some(text) = panic.downcast_ref::<String>() {
        text
    } else {
        "no message"
    }
}

/// Gives the message of the last error on the calling thread.
///
/// # Returns
/// The message, or null when the last call on this thread succeeded. The text belongs to the
/// library and is good until the next kpm call on the same thread; it is not to be freed.
#[unsafe(no_mangle)]
pub extern "C" fn kpm_last_error_message() -> *const c_char {
    LAST_ERROR.with(|last| match last.borrow().as_ref() {
        Some(message) => message.as_ptr(),
        None => std::ptr::null(),
    })
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::last_error;

    #[test]
    fn test_guard_gives_ok_and_forgets_the_last_error() {
        guard(|| Err(FfiError::invalid_argument("first".into())));

        assert_eq!(guard(|| Ok(())), KPM_OK);
        assert!(kpm_last_error_message().is_null());
    }

    #[test]
    fn test_guard_keeps_the_message_of_an_error() {
        let status = guard(|| Err(FfiError::invalid_argument("`name` is null".into())));

        assert_eq!(status, KPM_ERROR_INVALID_ARGUMENT);
        assert_eq!(last_error(), "`name` is null");
    }

    #[test]
    fn test_guard_catches_a_panic() {
        let status = guard(|| panic!("boom"));

        assert_eq!(status, KPM_ERROR_PANIC);
        assert_eq!(last_error(), "kpm hit a bug: boom");
    }

    #[test]
    fn test_io_errors_map_to_their_statuses() {
        for (kind, status) in [
            (ErrorKind::NotFound, KPM_ERROR_NOT_FOUND),
            (ErrorKind::InvalidInput, KPM_ERROR_INVALID_ARGUMENT),
            (ErrorKind::Unsupported, KPM_ERROR_UNSUPPORTED),
            (ErrorKind::PermissionDenied, KPM_ERROR_IO),
        ] {
            let error: FfiError = std::io::Error::new(kind, "message").into();
            assert_eq!(error.status, status, "{kind:?}");
        }
    }
}
