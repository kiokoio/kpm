//! Builds the `.tar.gz` archive a package is published in.
use flate2::{Compression, write::GzEncoder};
use std::io::Error;
use tar::{Builder, EntryType, Header};

/// A `.tar.gz` archive being built in memory.
///
/// Nothing about when, where or by whom it was built goes into it, so the same files added in
/// the same order give the same bytes. A push that was cut short relies on that to be run again.
pub struct TarGz(Builder<GzEncoder<Vec<u8>>>);

impl TarGz {
    /// Starts an empty archive.
    ///
    /// # Returns
    /// The archive.
    pub fn new() -> Self {
        Self(Builder::new(GzEncoder::new(
            Vec::new(),
            Compression::default(),
        )))
    }

    /// Adds a file to the archive.
    ///
    /// # Arguments
    /// * `path` - the path of the file inside the archive, with `/` between directories
    /// * `contents` - the contents of the file
    /// * `executable` - whether the file can be run once it is unpacked
    ///
    /// # Returns
    /// Nothing, or an error when the path cannot be put in an archive.
    pub fn add(&mut self, path: &str, contents: &[u8], executable: bool) -> Result<(), Error> {
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::Regular);
        header.set_size(contents.len() as u64);
        header.set_mode(if executable { 0o755 } else { 0o644 });
        self.0.append_data(&mut header, path, contents)
    }

    /// Finishes the archive.
    ///
    /// # Returns
    /// The bytes of the archive.
    pub fn finish(self) -> Result<Vec<u8>, Error> {
        self.0.into_inner()?.finish()
    }
}
