//! Defines the errors around models.
use crate::auth::google::TokenError;
use crate::pull::google::package_types::pull_bin::PullError;

/// A error for data models.
#[derive(Debug, Clone)]
pub enum ModelError {
    /// Holds the information around errors for handling binaries pulled and pushed
    /// from the artifact registry.
    Binary(String),
    /// Holds what is wrong with a bundle or its manifest.
    Bundle(String),
}

/// An error of asking a registry about its packages.
#[derive(Debug)]
pub enum RegistryError {
    /// The local store or the profile in it could not be read.
    Store(std::io::Error),
    /// No token for the registry could be had.
    Token(TokenError),
    /// The request could not be made, or the registry refused it.
    Request(reqwest::Error),
    /// What was asked for cannot be had: the machine is not a supported target, or the
    /// registry holds nothing to give, or a bundle that is not whole.
    Model(ModelError),
    /// A download does not match its checksum, or the checksum could not be read.
    Checksum(String),
    /// What is being pushed is already on the registry, where a version never changes.
    AlreadyExists(String),
    /// The registry refused a push or did not finish it.
    Refused(String),
}

impl From<std::io::Error> for RegistryError {
    fn from(value: std::io::Error) -> Self {
        Self::Store(value)
    }
}

impl From<TokenError> for RegistryError {
    fn from(value: TokenError) -> Self {
        Self::Token(value)
    }
}

impl From<ModelError> for RegistryError {
    fn from(value: ModelError) -> Self {
        Self::Model(value)
    }
}

impl From<PullError> for RegistryError {
    fn from(value: PullError) -> Self {
        match value {
            PullError::NetworkError(error) => Self::Request(error),
            PullError::FileError(error) => Self::Store(error),
            PullError::Checksum(message) => Self::Checksum(message),
        }
    }
}

impl From<reqwest::Error> for RegistryError {
    fn from(value: reqwest::Error) -> Self {
        Self::Request(value)
    }
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistryError::Store(error) => write!(f, "{error}"),
            RegistryError::Token(error) => write!(f, "{error}"),
            RegistryError::Request(error) => write!(f, "request to the registry failed: {error}"),
            RegistryError::Model(ModelError::Binary(message) | ModelError::Bundle(message)) => {
                write!(f, "{message}")
            }
            RegistryError::Checksum(message) => write!(f, "{message}"),
            RegistryError::AlreadyExists(file_name) => {
                write!(f, "`{file_name}` is already on the registry")
            }
            RegistryError::Refused(message) => {
                write!(f, "the registry refused the upload: {message}")
            }
        }
    }
}

impl std::error::Error for RegistryError {}
