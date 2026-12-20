//! Providers and profiles as C passes them.
use super::errors::FfiError;
use super::strings::required_str;
use kpm_core::models::profile::{Profile, Provider};
use std::ffi::c_char;

/// Google Artifact Registry, as the `provider` argument of the C functions.
pub const KPM_PROVIDER_GOOGLE: u32 = 0;

/// Reads the provider C passed in.
///
/// # Arguments
/// * `provider` - one of the `KPM_PROVIDER_` values
///
/// # Returns
/// The provider, or an error for a value that is none of them.
pub fn provider_from(provider: u32) -> Result<Provider, FfiError> {
    match provider {
        KPM_PROVIDER_GOOGLE => Ok(Provider::Google),
        other => Err(FfiError::invalid_argument(format!(
            "`provider` is {other}, which is not a provider"
        ))),
    }
}

/// Builds a Google profile from the strings C passed in.
///
/// # Arguments
/// * `project` - the Google Cloud project the repository is in
/// * `location` - the location of the repository
/// * `repository` - the name of the repository
///
/// # Returns
/// The profile, or an error when a string is null or not UTF-8.
///
/// # Safety
/// Each pointer must be null or point at a NUL-terminated string.
pub unsafe fn google_profile_from(
    project: *const c_char,
    location: *const c_char,
    repository: *const c_char,
) -> Result<Profile, FfiError> {
    Ok(Profile::new_google(
        unsafe { required_str(project, "project") }?,
        unsafe { required_str(location, "location") }?,
        unsafe { required_str(repository, "repository") }?,
    ))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_provider_from_knows_google_and_rejects_the_rest() {
        assert_eq!(
            provider_from(KPM_PROVIDER_GOOGLE).expect("should read"),
            Provider::Google
        );
        let error = provider_from(41).expect_err("not a provider");
        assert_eq!(error.message, "`provider` is 41, which is not a provider");
    }
}
