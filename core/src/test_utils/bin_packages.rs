//! Binary packages for tests.
use super::store::temp_store;
use crate::api::bin_packages::create::create_package_core;
use crate::local_store::dirs::PackageManagerStore;
use crate::pull::google::checks::to_hex;
use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use std::env::consts::EXE_SUFFIX;

/// Gives a store on its own temporary directory holding a directory for each package and
/// version given.
///
/// # Arguments
/// * `test_name` - a name no other test uses
/// * `packages` - the package name and version of each directory to create
///
/// # Returns
/// The store.
pub fn store_with_packages(test_name: &str, packages: &[(&str, &str)]) -> PackageManagerStore {
    let store = temp_store(test_name);
    for (package, version) in packages {
        create_package_core(&store, package, version).expect("should create");
    }
    store
}

/// Gives the file name of a package's binary on the machine the tests run on.
///
/// # Arguments
/// * `package` - the name of the package
///
/// # Returns
/// The file name, with `.exe` on Windows.
pub fn binary_name(package: &str) -> String {
    format!("{package}{EXE_SUFFIX}")
}

/// Gives a store on its own temporary directory holding, for each package and version given,
/// a directory with the package's binary in it. The binary's contents are its version.
///
/// # Arguments
/// * `test_name` - a name no other test uses
/// * `packages` - the package name and version of each binary to create
///
/// # Returns
/// The store.
pub fn store_with_binaries(test_name: &str, packages: &[(&str, &str)]) -> PackageManagerStore {
    let store = store_with_packages(test_name, packages);
    for (package, version) in packages {
        let directory = create_package_core(&store, package, version).expect("should create");
        std::fs::write(directory.join(binary_name(package)), version).expect("should write");
    }
    store
}

/// Builds a `.tar.gz` archive in memory.
///
/// # Arguments
/// * `files` - the path inside the archive and the contents of each file, all executable
///
/// # Returns
/// The bytes of the archive.
pub fn tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (path, contents) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, path, *contents)
            .expect("should add the file");
    }
    builder
        .into_inner()
        .expect("should finish the archive")
        .finish()
        .expect("should finish the compression")
}

/// Builds the checksum file the registry holds beside a file, as `sha256sum` writes it.
///
/// # Arguments
/// * `contents` - the bytes of the file the checksum is of
/// * `file_name` - the name of that file
///
/// # Returns
/// The bytes of the checksum file.
pub fn checksum_file(contents: &[u8], file_name: &str) -> Vec<u8> {
    format!("{}  {file_name}\n", to_hex(&Sha256::digest(contents))).into_bytes()
}
