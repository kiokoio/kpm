//! Lists the versions of a binary package a registry holds.
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{
        error::RegistryError,
        profile::{Profile, Provider},
    },
    pull::google::{
        list::list_versions,
        request_meta::{REGISTRY_HOST, base_url_at},
    },
};
use reqwest::Client;
use tokio::runtime::Builder;

/// Lists the versions of a package in the repository a profile points at.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
pub async fn list_remote_versions(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
) -> Result<Vec<String>, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => get_google_token().await?.access_token,
    };
    list_remote_versions_core(
        &store,
        provider,
        profile_name,
        package,
        REGISTRY_HOST,
        &token,
    )
    .await
}

/// Lists the versions of a package in the repository a profile points at, with the store, the
/// registry and the token given to it, so a test can use a store and a server of its own.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn list_remote_versions_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    registry_host: &str,
    token: &str,
) -> Result<Vec<String>, RegistryError> {
    match get_profile_core(store, provider, profile_name)? {
        Profile::Google {
            project,
            location,
            repository,
        } => {
            let base = base_url_at(registry_host, &project, &location, &repository);
            Ok(list_versions(&Client::new(), &base, package, token).await?)
        }
    }
}

/// Blocks on [`list_remote_versions`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
pub fn blocking_list_remote_versions(
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
) -> Result<Vec<String>, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => {
            let runtime = Builder::new_current_thread().enable_all().build()?;
            runtime.block_on(get_google_token())?.access_token
        }
    };
    blocking_list_remote_versions_core(
        &store,
        provider,
        profile_name,
        package,
        REGISTRY_HOST,
        &token,
    )
}

/// Blocks on [`list_remote_versions_core`] on a current-thread runtime of its own, for a caller that has no
/// async runtime. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `package` - the name of the package
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub fn blocking_list_remote_versions_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    package: &str,
    registry_host: &str,
    token: &str,
) -> Result<Vec<String>, RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(list_remote_versions_core(
        store,
        provider,
        profile_name,
        package,
        registry_host,
        token,
    ))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::google_serve::serve;
    use crate::test_utils::profiles::store_with_profiles;
    use std::fs::remove_dir_all;
    use std::io::ErrorKind;
    use tokio::runtime::Runtime;

    static VERSIONS: &str = r#"{
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.1"},
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.2"}
        ]
    }"#;

    #[test]
    fn test_blocking_list_needs_no_runtime_of_its_own() {
        let store = store_with_profiles("bin-remote-versions-blocking", &["test"], Some("test"));
        // the registry stands in on a runtime of its own, since the call under test must not
        // run inside one
        let server_runtime = Runtime::new().expect("should build a runtime");
        let (host, server) = server_runtime.block_on(serve(vec![VERSIONS]));

        let versions = blocking_list_remote_versions_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            &host,
            "token",
        )
        .expect("should list the versions");

        assert_eq!(versions, vec!["v0.1.1", "v0.1.2"]);
        let requests = server_runtime
            .block_on(server)
            .expect("the server should finish");
        assert_eq!(requests.len(), 1);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_list_uses_the_selected_profile() {
        let store = store_with_profiles(
            "bin-remote-versions-selected",
            &["releases", "test"],
            Some("test"),
        );
        let (host, server) = serve(vec![VERSIONS]).await;

        let versions = list_remote_versions_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            &host,
            "token",
        )
        .await
        .expect("should list the versions");

        assert_eq!(versions, vec!["v0.1.1", "v0.1.2"]);
        let requests = server.await.expect("the server should finish");
        assert!(requests[0].starts_with(
            "GET /projects/something-123456/locations/europe-west2/repositories/test/packages/kioko-compiler/versions?"
        ));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("authorization: bearer token")
        );
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_list_uses_the_named_profile() {
        let store = store_with_profiles(
            "bin-remote-versions-named",
            &["releases", "test"],
            Some("test"),
        );
        let (host, server) = serve(vec![VERSIONS]).await;

        list_remote_versions_core(
            &store,
            Provider::Google,
            Some("releases"),
            "kioko-compiler",
            &host,
            "token",
        )
        .await
        .expect("should list the versions");

        let requests = server.await.expect("the server should finish");
        assert!(requests[0].starts_with(
            "GET /projects/something-123456/locations/europe-west2/repositories/releases/packages/kioko-compiler/versions?"
        ));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_list_without_a_profile_is_an_error_and_makes_no_request() {
        let store = store_with_profiles("bin-remote-versions-no-profile", &["releases"], None);

        // nothing listens on this host, so a request would fail as a request error instead
        let error = list_remote_versions_core(
            &store,
            Provider::Google,
            None,
            "kioko-compiler",
            "http://127.0.0.1:1",
            "token",
        )
        .await
        .expect_err("should have no profile to use");

        match error {
            RegistryError::Store(error) => assert_eq!(error.kind(), ErrorKind::NotFound),
            other => panic!("expected a store error, got {other:?}"),
        }
        remove_dir_all(&store.base_path).expect("should clean up");
    }
}
