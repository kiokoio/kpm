use serde::{Deserialize, Serialize};

/// The name of the file holding a profile, inside the profile's directory.
pub static PROFILE_FILE_NAME: &str = "profile.json";

/// The name of the file holding a provider's metadata, inside the provider's directory.
pub static PROFILE_META_FILE_NAME: &str = "metadata.json";

#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
#[serde(tag = "provider", rename_all = "lowercase")]
pub enum Profile {
    Google {
        project: String,
        location: String,
        repository: String,
    },
}

impl Profile {
    /// Gives the provider the profile belongs to.
    ///
    /// # Returns
    /// The provider.
    pub fn provider(&self) -> Provider {
        match self {
            Profile::Google { .. } => Provider::Google,
        }
    }

    pub fn provider_name(&self) -> &'static str {
        match self {
            Profile::Google { .. } => "google",
        }
    }

    pub fn new_google(project: &str, location: &str, repository: &str) -> Self {
        Self::Google {
            project: project.into(),
            location: location.into(),
            repository: repository.into(),
        }
    }
}

/// The registries a profile can point at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// Google Artifact Registry.
    Google,
}

impl Provider {
    /// Gives the name of the provider's directory under the profiles directory.
    ///
    /// # Returns
    /// The directory name.
    pub fn dir_name(&self) -> &'static str {
        match self {
            Provider::Google => "google",
        }
    }
}

/// What is remembered about a provider's profiles, kept in one file per provider.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ProfileMeta {
    /// The name of the profile used when none is named, if one has been selected.
    #[serde(default)]
    pub selected: Option<String>,
}
