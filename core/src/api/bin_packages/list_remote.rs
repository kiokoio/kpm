//! Lists the binary packages a registry holds.
use crate::{
    api::profiles::get::get_profile_core,
    auth::google::get_google_token,
    local_store::dirs::PackageManagerStore,
    models::{
        error::RegistryError,
        profile::{Profile, Provider},
    },
    pull::google::{
        list::list_packages,
        request_meta::{REGISTRY_HOST, base_url_at},
    },
};
use reqwest::Client;
use tokio::runtime::Builder;

/// Lists the names of the packages in the repository a profile points at.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
pub async fn list_remote_packages(
    provider: Provider,
    profile_name: Option<&str>,
) -> Result<Vec<String>, RegistryError> {
    let store = PackageManagerStore::new()?;
    // the profile is looked for before a token is asked for, so a missing profile is the error
    // reported rather than missing credentials
    get_profile_core(&store, provider, profile_name)?;
    let token = match provider {
        Provider::Google => get_google_token().await?.access_token,
    };
    list_remote_packages_core(&store, provider, profile_name, REGISTRY_HOST, &token).await
}

/// Lists the names of the packages in the repository a profile points at, with the store, the
/// registry and the token given to it, so a test can use a store and a server of its own.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub async fn list_remote_packages_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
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
            Ok(list_packages(&Client::new(), &base, token).await?)
        }
    }
}

/// Blocks on [`list_remote_packages`] instead of awaiting it, for a caller that has no async runtime of its
/// own. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
pub fn blocking_list_remote_packages(
    provider: Provider,
    profile_name: Option<&str>,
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
    blocking_list_remote_packages_core(&store, provider, profile_name, REGISTRY_HOST, &token)
}

/// Blocks on [`list_remote_packages_core`] on a current-thread runtime of its own, for a caller that has no
/// async runtime. Must not be called from inside an async runtime.
///
/// # Arguments
/// * `store` - the store the profile is in
/// * `provider` - the provider of the registry
/// * `profile_name` - the name of the profile, or `None` for the provider's selected profile
/// * `registry_host` - the URL of the registry
/// * `token` - the bearer token for the registry
pub fn blocking_list_remote_packages_core(
    store: &PackageManagerStore,
    provider: Provider,
    profile_name: Option<&str>,
    registry_host: &str,
    token: &str,
) -> Result<Vec<String>, RegistryError> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(list_remote_packages_core(
        store,
        provider,
        profile_name,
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

    static PACKAGES: &str = r#"{
        "packages": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler"},
            {"name": "projects/p/locations/l/repositories/r/packages/other"}
        ]
    }"#;

    #[test]
    fn test_blocking_list_needs_no_runtime_of_its_own() {
        let store = store_with_profiles("bin-remote-blocking", &["test"], Some("test"));
        // the registry stands in on a runtime of its own, since the call under test must not
        // run inside one
        let server_runtime = Runtime::new().expect("should build a runtime");
        let (host, server) = server_runtime.block_on(serve(vec![PACKAGES]));

        let packages =
            blocking_list_remote_packages_core(&store, Provider::Google, None, &host, "token")
                .expect("should list the packages");

        assert_eq!(packages, vec!["kioko-compiler", "other"]);
        let requests = server_runtime
            .block_on(server)
            .expect("the server should finish");
        assert_eq!(requests.len(), 1);
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_list_uses_the_selected_profile() {
        let store = store_with_profiles("bin-remote-selected", &["releases", "test"], Some("test"));
        let (host, server) = serve(vec![PACKAGES]).await;

        let packages = list_remote_packages_core(&store, Provider::Google, None, &host, "token")
            .await
            .expect("should list the packages");

        assert_eq!(packages, vec!["kioko-compiler", "other"]);
        let requests = server.await.expect("the server should finish");
        assert!(requests[0].starts_with(
            "GET /projects/something-123456/locations/europe-west2/repositories/test/packages?"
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
        let store = store_with_profiles("bin-remote-named", &["releases", "test"], Some("test"));
        let (host, server) = serve(vec![PACKAGES]).await;

        list_remote_packages_core(&store, Provider::Google, Some("releases"), &host, "token")
            .await
            .expect("should list the packages");

        let requests = server.await.expect("the server should finish");
        assert!(requests[0].starts_with(
            "GET /projects/something-123456/locations/europe-west2/repositories/releases/packages?"
        ));
        remove_dir_all(&store.base_path).expect("should clean up");
    }

    #[tokio::test]
    async fn test_list_without_a_profile_is_an_error_and_makes_no_request() {
        let store = store_with_profiles("bin-remote-no-profile", &["releases"], None);

        // nothing listens on this host, so a request would fail as a request error instead
        let error = list_remote_packages_core(
            &store,
            Provider::Google,
            None,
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
