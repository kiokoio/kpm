mod external_account;
mod keys;
mod metadata;
#[cfg(test)]
mod test_server;
mod token_extraction;
pub use keys::read_credentials;
pub use token_extraction::{AccessToken, TokenError, fetch_access_token};

pub async fn get_google_token() -> Result<AccessToken, TokenError> {
    fetch_access_token(read_credentials).await
}
