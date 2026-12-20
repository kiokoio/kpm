//! Text crossing between C and Rust: reading what C passes in, and handing C what it has to
//! free later.
use super::errors::FfiError;
use std::ffi::{CStr, CString, c_char};
use std::path::Path;
use std::ptr::null_mut;

/// A list of strings handed to C. Given back with `kpm_string_list_free`.
#[repr(C)]
pub struct KpmStringList {
    /// The strings, or null when there are none.
    pub items: *mut *mut c_char,
    /// How many strings there are.
    pub len: usize,
}

/// Reads a string C passed in that has to be there.
///
/// # Arguments
/// * `pointer` - the string from C
/// * `argument` - the name of the argument, for the error
///
/// # Returns
/// The text, or an error when the pointer is null or the text is not UTF-8.
///
/// # Safety
/// `pointer` must be null or point at a NUL-terminated string that outlives `'a`.
pub unsafe fn required_str<'a>(
    pointer: *const c_char,
    argument: &str,
) -> Result<&'a str, FfiError> {
    unsafe { optional_str(pointer, argument) }?
        .ok_or_else(|| FfiError::invalid_argument(format!("`{argument}` is null")))
}

/// Reads a string C passed in that may be left out by passing null.
///
/// # Arguments
/// * `pointer` - the string from C, or null
/// * `argument` - the name of the argument, for the error
///
/// # Returns
/// The text, `None` for null, or an error when the text is not UTF-8.
///
/// # Safety
/// `pointer` must be null or point at a NUL-terminated string that outlives `'a`.
pub unsafe fn optional_str<'a>(
    pointer: *const c_char,
    argument: &str,
) -> Result<Option<&'a str>, FfiError> {
    if pointer.is_null() {
        return Ok(None);
    }
    unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .map(Some)
        .map_err(|_| FfiError::invalid_argument(format!("`{argument}` is not UTF-8")))
}

/// Reads an array of strings C passed in.
///
/// # Arguments
/// * `pointer` - the array from C, which may be null when `len` is 0
/// * `len` - how many strings the array holds
/// * `argument` - the name of the argument, for the error
///
/// # Returns
/// The texts, or an error when the array or one of its strings is null or not UTF-8.
///
/// # Safety
/// `pointer` must point at `len` pointers, each null or a NUL-terminated string, all outliving
/// `'a`.
pub unsafe fn str_array<'a>(
    pointer: *const *const c_char,
    len: usize,
    argument: &str,
) -> Result<Vec<&'a str>, FfiError> {
    if len == 0 {
        return Ok(Vec::new());
    }
    if pointer.is_null() {
        return Err(FfiError::invalid_argument(format!(
            "`{argument}` is null but its length is {len}"
        )));
    }
    (0..len)
        .map(|index| unsafe { required_str(*pointer.add(index), &format!("{argument}[{index}]")) })
        .collect()
}

/// Copies text into a string C can hold.
///
/// # Arguments
/// * `value` - the text
///
/// # Returns
/// The string, or an error when the text holds a NUL.
pub fn to_c_string(value: &str) -> Result<CString, FfiError> {
    CString::new(value).map_err(|_| FfiError {
        status: super::errors::KPM_ERROR_IO,
        message: format!(
            "`{}` holds a NUL and cannot be given to C",
            value.escape_default()
        ),
    })
}

/// Where a C function writes a string it gives back. Emptied when made, so the caller's
/// pointer is null unless the call succeeds.
pub struct StringOut(*mut *mut c_char);

impl StringOut {
    /// Takes the place C gave to write a string to, and sets it to null.
    ///
    /// # Arguments
    /// * `out` - where C wants the string
    /// * `argument` - the name of the argument, for the error
    ///
    /// # Returns
    /// The place, or an error when it is null.
    ///
    /// # Safety
    /// `out` must be null or point at a `char *` that can be written until the call returns.
    pub unsafe fn new(out: *mut *mut c_char, argument: &str) -> Result<Self, FfiError> {
        if out.is_null() {
            return Err(FfiError::invalid_argument(format!("`{argument}` is null")));
        }
        unsafe { *out = null_mut() };
        Ok(Self(out))
    }

    /// Hands C a string, which it gives back with `kpm_string_free`.
    ///
    /// # Arguments
    /// * `value` - the string
    pub fn set(&self, value: CString) {
        // `new` was promised the place can be written
        unsafe { *self.0 = value.into_raw() };
    }

    /// Hands C a copy of some text.
    ///
    /// # Arguments
    /// * `value` - the text
    ///
    /// # Returns
    /// Nothing, or an error when the text holds a NUL.
    pub fn write(&self, value: &str) -> Result<(), FfiError> {
        self.set(to_c_string(value)?);
        Ok(())
    }

    /// Hands C a path as text.
    ///
    /// # Arguments
    /// * `path` - the path
    ///
    /// # Returns
    /// Nothing, or an error when the path is not UTF-8.
    pub fn write_path(&self, path: &Path) -> Result<(), FfiError> {
        let text = path.to_str().ok_or_else(|| FfiError {
            status: super::errors::KPM_ERROR_IO,
            message: format!("the path `{}` is not UTF-8", path.display()),
        })?;
        self.write(text)
    }
}

/// Where a C function writes a list of strings it gives back. Emptied when made, so the
/// caller's list is empty unless the call succeeds.
pub struct ListOut(*mut KpmStringList);

impl ListOut {
    /// Takes the place C gave to write a list to, and empties it.
    ///
    /// # Arguments
    /// * `out` - where C wants the list
    /// * `argument` - the name of the argument, for the error
    ///
    /// # Returns
    /// The place, or an error when it is null.
    ///
    /// # Safety
    /// `out` must be null or point at a `KpmStringList` that can be written until the call
    /// returns.
    pub unsafe fn new(out: *mut KpmStringList, argument: &str) -> Result<Self, FfiError> {
        if out.is_null() {
            return Err(FfiError::invalid_argument(format!("`{argument}` is null")));
        }
        unsafe {
            *out = KpmStringList {
                items: null_mut(),
                len: 0,
            }
        };
        Ok(Self(out))
    }

    /// Hands C a list of strings, which it gives back with `kpm_string_list_free`.
    ///
    /// # Arguments
    /// * `values` - the strings
    ///
    /// # Returns
    /// Nothing, or an error when one of the strings holds a NUL.
    pub fn write(&self, values: Vec<String>) -> Result<(), FfiError> {
        if values.is_empty() {
            return Ok(());
        }
        // every string is copied before any is handed over, so an error leaves nothing behind
        let strings = values
            .iter()
            .map(|value| to_c_string(value))
            .collect::<Result<Vec<CString>, FfiError>>()?;
        let items: Box<[*mut c_char]> = strings.into_iter().map(CString::into_raw).collect();
        let len = items.len();
        let items = Box::into_raw(items) as *mut *mut c_char;
        // `new` was promised the place can be written
        unsafe { *self.0 = KpmStringList { items, len } };
        Ok(())
    }
}

/// Frees a string the library gave out. Null is allowed and does nothing.
///
/// # Arguments
/// * `string` - the string to free
///
/// # Safety
/// `string` must be null or a string this library gave out that has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_string_free(string: *mut c_char) {
    if !string.is_null() {
        drop(unsafe { CString::from_raw(string) });
    }
}

/// Frees a list the library gave out and empties it, so freeing it twice does nothing. Null
/// is allowed and does nothing.
///
/// # Arguments
/// * `list` - the list to free
///
/// # Safety
/// `list` must be null or point at a list this library filled in, or an emptied one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kpm_string_list_free(list: *mut KpmStringList) {
    if list.is_null() {
        return;
    }
    let KpmStringList { items, len } = unsafe { std::ptr::read(list) };
    unsafe {
        *list = KpmStringList {
            items: null_mut(),
            len: 0,
        }
    };
    if items.is_null() {
        return;
    }
    let items = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(items, len)) };
    for item in items.iter() {
        unsafe { kpm_string_free(*item) };
    }
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::{c, take_list, take_string};

    #[test]
    fn test_required_str_reads_text_and_rejects_null_and_bad_utf8() {
        let text = c("kioko-compiler");
        assert_eq!(
            unsafe { required_str(text.as_ptr(), "package") }.expect("should read"),
            "kioko-compiler"
        );

        let error = unsafe { required_str(std::ptr::null(), "package") }.expect_err("null");
        assert_eq!(error.message, "`package` is null");

        let bad = CString::new(vec![0xff, 0xfe]).expect("no NUL");
        let error = unsafe { required_str(bad.as_ptr(), "package") }.expect_err("not UTF-8");
        assert_eq!(error.message, "`package` is not UTF-8");
    }

    #[test]
    fn test_optional_str_gives_none_for_null() {
        assert_eq!(
            unsafe { optional_str(std::ptr::null(), "version") }.expect("should read"),
            None
        );
    }

    #[test]
    fn test_str_array_reads_every_string_and_names_a_null_one() {
        let (first, second) = (c("--check"), c("a b"));
        let array = [first.as_ptr(), second.as_ptr()];
        assert_eq!(
            unsafe { str_array(array.as_ptr(), 2, "args") }.expect("should read"),
            ["--check", "a b"]
        );
        assert!(
            unsafe { str_array(std::ptr::null(), 0, "args") }
                .expect("an empty array may be null")
                .is_empty()
        );

        let array = [first.as_ptr(), std::ptr::null()];
        let error = unsafe { str_array(array.as_ptr(), 2, "args") }.expect_err("a null string");
        assert_eq!(error.message, "`args[1]` is null");
    }

    #[test]
    fn test_string_out_is_null_until_written() {
        let mut out = c("stale").into_raw();
        let stale = out;
        let place = unsafe { StringOut::new(&mut out, "out") }.expect("should take");
        assert!(out.is_null());
        unsafe { kpm_string_free(stale) };

        place.write("fresh").expect("should write");
        assert_eq!(take_string(out), "fresh");
    }

    #[test]
    fn test_list_out_round_trips_and_frees_twice_safely() {
        let mut list = KpmStringList {
            items: null_mut(),
            len: 7,
        };
        let place = unsafe { ListOut::new(&mut list, "out") }.expect("should take");
        assert_eq!(list.len, 0);

        place
            .write(vec!["v0.9.0".into(), "v0.10.0".into()])
            .expect("should write");
        assert_eq!(list.len, 2);
        // take_list frees the list, which empties it; a second free then has nothing to do
        assert_eq!(take_list(&mut list), ["v0.9.0", "v0.10.0"]);
        assert!(list.items.is_null());
        unsafe { kpm_string_list_free(&mut list) };
        unsafe { kpm_string_list_free(null_mut()) };
    }
}
