//! Pushes a binary to the registry, the way `pull_bin` expects to find it.
//!
//! The binary is put in an archive on its own, named after its package, and published under
//! the name the pull asks for with its checksum beside it.
use super::archive::TarGz;
use super::upload::{PushError, PushTarget, push_archive};
use crate::{
    local_store::paths::check_directory_name,
    models::{
        binary::{BinaryExtension, BinaryMeta},
        error::ModelError,
        os::OperatingSystem,
    },
};
use std::io::{Error, ErrorKind};
use std::path::Path;

/// Pushes the binary of a package for one operating system. A version holds one for each, so
/// this is called once per operating system the package is built for.
///
/// # Arguments
/// * `target` - the version being pushed, and where to
/// * `os` - the operating system the binary is built for, which need not be this machine's
/// * `binary` - the path of the binary, whose file name does not have to be the package's
///
/// # Returns
/// Nothing, or an error when there is no file at the path, the version already has a binary
/// for the operating system, or the upload failed. Windows is refused, since its archives are
/// `.zip` files, which can be neither packed nor unpacked yet.
pub async fn push_binary(
    target: &PushTarget<'_>,
    os: OperatingSystem,
    binary: &Path,
) -> Result<(), PushError> {
    // names a pull could not use are not let onto the registry
    check_directory_name(target.package)?;
    check_directory_name(target.version)?;
    let package_extension = BinaryExtension::archive_for(os);
    if package_extension != BinaryExtension::Tar {
        let extension: String = (&package_extension).into();
        return Err(ModelError::Binary(format!(
            "packing `{extension}` files is not supported yet"
        ))
        .into());
    }
    if !binary.is_file() {
        return Err(PushError::FileError(Error::new(
            ErrorKind::NotFound,
            format!("there is no binary at `{}`", binary.display()),
        )));
    }

    let mut archive = TarGz::new();
    archive.add(target.package, &std::fs::read(binary)?, true)?;
    let file_name: String = (&BinaryMeta {
        version: target.version.into(),
        package_name: target.package.into(),
        os,
        package_extension,
    })
        .into();
    push_archive(target, &file_name, archive.finish()?).await
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::api::bin_packages::pull_version::pull_version_core;
    use crate::models::profile::Provider;
    use crate::test_utils::google_registry::StandInRegistry;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::{create_dir_all, read, remove_dir_all, write};

    fn target<'a>(host: &'a str, package: &'a str) -> PushTarget<'a> {
        PushTarget {
            host,
            project: "something-123456",
            location: "europe-west2",
            repository: "test",
            package,
            version: "v0.1.2",
            token: "token",
        }
    }

    // the archives of Windows can be neither packed nor unpacked yet
    #[cfg(unix)]
    #[tokio::test]
    async fn test_a_pushed_binary_can_be_pulled_and_run() {
        use std::os::unix::fs::PermissionsExt;
        let store = store_with_profiles("push-bin", &["test"], Some("test"));
        // neither named after the package nor marked as executable
        let binary = store.base_path.join("build-output");
        write(&binary, "#!/bin/sh\nexit 0\n").expect("should write");
        let registry = StandInRegistry::start().await;
        let os = OperatingSystem::current().expect("a supported machine");

        push_binary(&target(&registry.host, "kioko-compiler"), os, &binary)
            .await
            .expect("should push");
        let pulled = pull_version_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "v0.1.2",
            &registry.host,
            "token",
        )
        .await
        .expect("should pull what was pushed");

        assert!(pulled.ends_with("kioko-compiler/v0.1.2/kioko-compiler"));
        assert_eq!(
            read(&pulled).expect("should read"),
            read(&binary).expect("should read")
        );
        let mode = pulled.metadata().expect("should stat").permissions().mode();
        assert_eq!(mode & 0o111, 0o111);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_what_cannot_be_pushed_is_refused_before_the_registry_is_asked() {
        let store = store_with_profiles("push-bin-refused", &["test"], None);
        let binary = store.base_path.join("kioko-compiler");
        write(&binary, "binary").expect("should write");
        let directory = store.base_path.join("directory");
        create_dir_all(&directory).expect("should create");
        let registry = StandInRegistry::start().await;

        for (package, os, path) in [
            ("kioko-compiler", OperatingSystem::WindowsX86, &binary),
            ("kioko-compiler", OperatingSystem::MacArm, &directory),
            ("../escape", OperatingSystem::MacArm, &binary),
        ] {
            push_binary(&target(&registry.host, package), os, path)
                .await
                .expect_err("should be refused");
        }

        assert!(registry.requests().is_empty());
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
