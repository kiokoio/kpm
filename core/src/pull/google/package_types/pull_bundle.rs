//! Names a bundle's archive on the registry. It is downloaded the way a binary's is.
//!
//! A bundle is a directory of files with a `manifest.json` at its top. It is published as one
//! archive with a checksum beside it, like a binary, but is the same for every machine, so its
//! name has no target in it.

// Naming conventions for a bundle being pulled from the registry.
//
// package:   the bundle's name                         cad-templates
// version:   the git tag, `v` included                 v0.1.2
//
// file name: <package>-<version>.tar.gz                cad-templates-v0.1.2.tar.gz
// checksum:  <file name>.sha256                        cad-templates-v0.1.2.tar.gz.sha256
// file id:   <package>:<version>:<file name>           cad-templates:v0.1.2:cad-templates-v0.1.2.tar.gz

/// Gives the name of a bundle's archive on the registry.
///
/// # Arguments
/// * `package` - the name of the package
/// * `version` - the version of the package
///
/// # Returns
/// The file name, which is the same for every operating system.
pub fn bundle_file_name(package: &str, version: &str) -> String {
    format!("{package}-{version}.tar.gz")
}
