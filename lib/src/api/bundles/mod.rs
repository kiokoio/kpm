//! The C functions for bundles, in the local store and on a registry.
pub mod create;
pub mod delete;
pub mod list_local;
pub mod list_remote;
pub mod list_versions_local;
pub mod list_versions_remote;
pub mod pull_latest;
pub mod pull_version;
pub mod push_version;
pub mod runs;
pub mod yield_path;

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::{
        create::kpm_create_bundle_core, delete::kpm_delete_bundle_core,
        list_local::kpm_list_local_bundles_core,
        list_versions_local::kpm_list_local_bundle_versions_core,
        pull_latest::kpm_blocking_pull_latest_bundle_core,
        pull_version::kpm_blocking_pull_bundle_version_core,
    };
    use crate::api::profiles::create::kpm_create_google_profile_core;
    use crate::ffi::errors::{KPM_ERROR_REQUEST, KPM_OK};
    use crate::ffi::provider::KPM_PROVIDER_GOOGLE;
    use crate::test_utils::{
        TestStore, add_bundle, c, empty_list, last_error, serve, take_list, take_string,
    };
    use std::path::PathBuf;
    use std::ptr::null_mut;

    // what these functions do is tested in the core, and how they read and give back text is
    // tested with binaries. What is left to test is that each one reaches bundles.

    #[test]
    fn test_local_functions_work_on_bundles() {
        let store = TestStore::new("bundle-local");
        // a binary of the same name, which none of these is to touch
        let binary = store.path.join("bin/tools/v9.9.9");
        std::fs::create_dir_all(&binary).expect("should create");
        let (bundle, version) = (c("tools"), c("v0.1.2"));
        let mut path = null_mut();
        let mut bundles = empty_list();
        let mut versions = empty_list();

        let statuses = unsafe {
            [
                kpm_create_bundle_core(store.handle, bundle.as_ptr(), version.as_ptr(), &mut path),
                kpm_list_local_bundles_core(store.handle, &mut bundles),
                kpm_list_local_bundle_versions_core(store.handle, bundle.as_ptr(), &mut versions),
                kpm_delete_bundle_core(store.handle, bundle.as_ptr(), version.as_ptr()),
            ]
        };

        assert_eq!(statuses, [KPM_OK; 4]);
        assert_eq!(
            PathBuf::from(take_string(path)),
            store.path.join("bundle/tools/v0.1.2")
        );
        assert_eq!(take_list(&mut bundles), ["tools"]);
        assert_eq!(take_list(&mut versions), ["v0.1.2"]);
        assert!(!store.path.join("bundle/tools").exists());
        assert!(binary.is_dir());
    }

    static VERSIONS: &str = r#"{
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/tools/versions/v0.9.0"},
            {"name": "projects/p/locations/l/repositories/r/packages/tools/versions/v0.10.0"}
        ]
    }"#;

    #[test]
    fn test_pulls_give_the_directory_of_the_bundle() {
        let store = TestStore::new("bundle-pull");
        unsafe {
            kpm_create_google_profile_core(
                store.handle,
                c("something-123456").as_ptr(),
                c("europe-west2").as_ptr(),
                c("test").as_ptr(),
                c("test").as_ptr(),
            )
        };
        // both versions are already here, so the versions are the only request
        let oldest = add_bundle(&store, "v0.9.0");
        let newest = add_bundle(&store, "v0.10.0");
        let (host, server) = serve(vec![VERSIONS]);
        let pull = |version: &str| {
            let mut path = null_mut();
            let status = unsafe {
                kpm_blocking_pull_bundle_version_core(
                    store.handle,
                    KPM_PROVIDER_GOOGLE,
                    c("test").as_ptr(),
                    c("tools").as_ptr(),
                    c(version).as_ptr(),
                    c("http://127.0.0.1:9").as_ptr(),
                    c("token").as_ptr(),
                    &mut path,
                )
            };
            (status, path)
        };

        let mut path = null_mut();
        let status = unsafe {
            kpm_blocking_pull_latest_bundle_core(
                store.handle,
                KPM_PROVIDER_GOOGLE,
                c("test").as_ptr(),
                c("tools").as_ptr(),
                c(&host).as_ptr(),
                c("token").as_ptr(),
                &mut path,
            )
        };
        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(PathBuf::from(take_string(path)), newest);
        assert_eq!(server.join().expect("the server should finish").len(), 1);

        let (status, path) = pull("v0.9.0");
        assert_eq!(status, KPM_OK, "{}", last_error());
        assert_eq!(PathBuf::from(take_string(path)), oldest);

        // one that is not here has to be asked for, and nothing is listening
        let (status, path) = pull("v0.1.0");
        assert_eq!(status, KPM_ERROR_REQUEST);
        assert!(path.is_null());
        assert!(!store.path.join("bundle/tools/v0.1.0").exists());
    }
}
