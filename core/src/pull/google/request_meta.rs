//! Primitives for making requests to the artifact registry.
use reqwest::Client;
use serde::Deserialize;

pub static REGISTRY_HOST: &str = "https://artifactregistry.googleapis.com/v1";

pub fn base_url(project: &str, location: &str, repository: &str) -> String {
    base_url_at(REGISTRY_HOST, project, location, repository)
}

/// Gives the URL of a repository on a host given to it, so a test can point at a server of
/// its own.
///
/// # Arguments
/// * `host` - the URL of the registry, [`REGISTRY_HOST`] outside tests
/// * `project` - the Google Cloud project the repository belongs to
/// * `location` - the region the repository is in
/// * `repository` - the name of the repository
pub fn base_url_at(host: &str, project: &str, location: &str, repository: &str) -> String {
    format!("{host}/projects/{project}/locations/{location}/repositories/{repository}")
}

// base_url("development-513611", "europe-west2", "kioko-kpm-test")
