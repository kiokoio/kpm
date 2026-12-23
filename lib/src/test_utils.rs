//! What the tests of the C functions share.
use crate::ffi::errors::{KPM_OK, kpm_last_error_message};
use crate::ffi::strings::{KpmStringList, kpm_string_free, kpm_string_list_free};
use crate::store::{KpmStore, kpm_store_at};
use std::env::temp_dir;
use std::ffi::{CStr, CString, c_char};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process;
use std::ptr::null_mut;
use std::thread::{JoinHandle, spawn};

/// Builds a C string for a test.
///
/// # Arguments
/// * `text` - the text
///
/// # Returns
/// The string.
pub fn c(text: &str) -> CString {
    CString::new(text).expect("no NUL in test text")
}

/// Reads a string a C function gave out, and frees it.
///
/// # Arguments
/// * `string` - the string from the C function
///
/// # Returns
/// The text.
pub fn take_string(string: *mut c_char) -> String {
    assert!(!string.is_null(), "the function gave no string");
    let text = unsafe { CStr::from_ptr(string) }
        .to_str()
        .expect("should be UTF-8")
        .to_string();
    unsafe { kpm_string_free(string) };
    text
}

/// Reads a list a C function gave out, and frees it.
///
/// # Arguments
/// * `list` - the list from the C function
///
/// # Returns
/// The texts.
pub fn take_list(list: &mut KpmStringList) -> Vec<String> {
    let texts = (0..list.len)
        .map(|index| {
            unsafe { CStr::from_ptr(*list.items.add(index)) }
                .to_str()
                .expect("should be UTF-8")
                .to_string()
        })
        .collect();
    unsafe { kpm_string_list_free(list) };
    texts
}

/// Gives an empty list for a C function to fill in.
///
/// # Returns
/// The list.
pub fn empty_list() -> KpmStringList {
    KpmStringList {
        items: null_mut(),
        len: 0,
    }
}

/// Reads the message of the last error on this thread.
///
/// # Returns
/// The message.
pub fn last_error() -> String {
    let message = kpm_last_error_message();
    assert!(!message.is_null(), "there is no last error");
    unsafe { CStr::from_ptr(message) }
        .to_str()
        .expect("should be UTF-8")
        .to_string()
}

/// A store handle on a temporary directory of its own, removed again when dropped.
pub struct TestStore {
    /// The handle the C functions take.
    pub handle: *mut KpmStore,
    /// The directory of the store.
    pub path: PathBuf,
}

impl TestStore {
    /// Opens a store on a directory no other test uses.
    ///
    /// # Arguments
    /// * `test_name` - a name no other test uses
    ///
    /// # Returns
    /// The store.
    pub fn new(test_name: &str) -> Self {
        let path = temp_dir().join(format!("kpm-lib-test-{}-{test_name}", process::id()));
        let _ = std::fs::remove_dir_all(&path);
        let mut handle = null_mut();
        let status =
            unsafe { kpm_store_at(c(path.to_str().expect("UTF-8")).as_ptr(), &mut handle) };
        assert_eq!(status, KPM_OK);
        Self { handle, path }
    }
}

impl Drop for TestStore {
    fn drop(&mut self) {
        unsafe { crate::store::kpm_store_free(self.handle) };
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Puts a version of the bundle `tools` in a store. Two of its files have the name `convert`,
/// and the contents of every file are the version.
///
/// # Arguments
/// * `store` - the store to put it in
/// * `version` - the version of the bundle
///
/// # Returns
/// The directory of the bundle.
pub fn add_bundle(store: &TestStore, version: &str) -> PathBuf {
    let directory = store.path.join("bundle/tools").join(version);
    for (name, path) in [
        ("a", "a/convert"),
        ("b", "b/convert"),
        ("docs", "docs/notes.txt"),
    ] {
        std::fs::create_dir_all(directory.join(name)).expect("should create");
        std::fs::write(directory.join(path), version).expect("should write");
    }
    let manifest = r#"{"files": [
        {"name": "convert", "path": "a/convert"},
        {"name": "convert", "path": "b/convert"},
        {"name": "notes.txt", "path": "docs/notes.txt"}
    ]}"#;
    std::fs::write(directory.join("manifest.json"), manifest).expect("should write");
    directory
}

/// Stands in for a registry: answers one request per body given, in order, with that body as
/// JSON, then stops.
///
/// # Arguments
/// * `bodies` - the body of each answer
///
/// # Returns
/// The URL of the stand-in, and a handle giving the requests it was sent.
pub fn serve(bodies: Vec<&'static str>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("should bind");
    let host = format!("http://{}", listener.local_addr().expect("an address"));
    let server = spawn(move || {
        let mut requests = Vec::new();
        for body in bodies {
            let (mut stream, _) = listener.accept().expect("should accept");
            let mut request = Vec::new();
            let mut buffer = [0u8; 1024];
            // a GET has no body, so the blank line ends it
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                let read = stream.read(&mut buffer).expect("should read");
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
            }
            requests.push(String::from_utf8_lossy(&request).into_owned());
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("should write");
        }
        requests
    });
    (host, server)
}
