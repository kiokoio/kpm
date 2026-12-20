use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct VersionPage {
    #[serde(default)]
    versions: Vec<Version>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct Version {
    name: String, // ends in /versions/v0.1.2
}

#[derive(Deserialize)]
struct PackagePage {
    #[serde(default)]
    packages: Vec<Package>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct Package {
    name: String, // ends in /packages/kioko-compiler
}

/// Lists the names of the packages in a repository, following every page.
///
/// # Arguments
/// * `client` - the client to make the requests with
/// * `base` - the URL of the repository on the registry
/// * `token` - the bearer token for the registry
pub async fn list_packages(
    client: &Client,
    base: &str,
    token: &str,
) -> Result<Vec<String>, reqwest::Error> {
    let url = format!("{base}/packages");
    let mut names = Vec::new();
    let mut page_token: Option<String> = None;

    loop {
        let mut request = client
            .get(&url)
            .bearer_auth(token)
            .query(&[("pageSize", "1000")]);
        if let Some(next) = &page_token {
            request = request.query(&[("pageToken", next)]);
        }
        let page: PackagePage = request.send().await?.error_for_status()?.json().await?;

        for package in page.packages {
            if let Some(name) = package.name.rsplit('/').next() {
                names.push(name.to_string());
            }
        }
        match page.next_page_token {
            Some(next) if !next.is_empty() => page_token = Some(next),
            _ => return Ok(names),
        }
    }
}

pub async fn list_versions(
    client: &Client,
    base: &str,
    package: &str,
    token: &str,
) -> Result<Vec<String>, reqwest::Error> {
    let url = format!("{base}/packages/{package}/versions");
    let mut tags = Vec::new();
    let mut page_token: Option<String> = None;

    loop {
        let mut request = client
            .get(&url)
            .bearer_auth(token)
            .query(&[("pageSize", "1000")]);
        if let Some(next) = &page_token {
            request = request.query(&[("pageToken", next)]);
        }
        let page: VersionPage = request.send().await?.error_for_status()?.json().await?;

        for version in page.versions {
            if let Some(tag) = version.name.rsplit('/').next() {
                tags.push(tag.to_string());
            }
        }
        match page.next_page_token {
            Some(next) if !next.is_empty() => page_token = Some(next),
            _ => return Ok(tags),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::test_utils::google_serve::serve;

    #[tokio::test]
    async fn test_list_versions_follows_pages() {
        let (base, server) = serve(vec![
            r#"{
                "versions": [
                    {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.1"},
                    {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.2"}
                ],
                "nextPageToken": "page-two"
            }"#,
            r#"{
                "versions": [
                    {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.1.3"}
                ]
            }"#,
        ])
        .await;

        let versions = list_versions(&Client::new(), &base, "kioko-compiler", "token")
            .await
            .expect("should list the versions");

        assert_eq!(versions, vec!["v0.1.1", "v0.1.2", "v0.1.3"]);

        let requests = server.await.expect("the server should finish");
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with("GET /packages/kioko-compiler/versions?pageSize=1000 "));
        assert!(requests[1].starts_with(
            "GET /packages/kioko-compiler/versions?pageSize=1000&pageToken=page-two "
        ));
        for request in &requests {
            assert!(
                request
                    .to_ascii_lowercase()
                    .contains("authorization: bearer token")
            );
        }
    }

    #[tokio::test]
    async fn test_list_packages_follows_pages() {
        let (base, server) = serve(vec![
            r#"{
                "packages": [
                    {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler"}
                ],
                "nextPageToken": "page-two"
            }"#,
            r#"{
                "packages": [
                    {"name": "projects/p/locations/l/repositories/r/packages/other"}
                ]
            }"#,
        ])
        .await;

        let packages = list_packages(&Client::new(), &base, "token")
            .await
            .expect("should list the packages");

        assert_eq!(packages, vec!["kioko-compiler", "other"]);

        let requests = server.await.expect("the server should finish");
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with("GET /packages?pageSize=1000 "));
        assert!(requests[1].starts_with("GET /packages?pageSize=1000&pageToken=page-two "));
        for request in &requests {
            assert!(
                request
                    .to_ascii_lowercase()
                    .contains("authorization: bearer token")
            );
        }
    }
}
