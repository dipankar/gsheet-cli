//! OAuth 2.0 authentication for interactive use

use crate::error::Result;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use std::path::Path;
use yup_oauth2::authenticator::Authenticator;

/// Create an OAuth 2.0 authenticator using the installed application flow.
/// May open an interactive browser flow (used by `gsheet auth login`).
pub async fn create_oauth_authenticator(
    client_secret_path: &Path,
    token_cache_path: &Path,
) -> Result<Authenticator<HttpsConnector<HttpConnector>>> {
    super::create_oauth_authenticator_v2(client_secret_path, token_cache_path, true).await
}

/// Check if OAuth tokens exist and are valid
#[allow(dead_code)]
pub async fn check_oauth_tokens(token_cache_path: &Path) -> bool {
    if !token_cache_path.exists() {
        return false;
    }

    // Try to read and parse the token file
    match std::fs::read_to_string(token_cache_path) {
        Ok(contents) => {
            // Basic check - if file has content and is valid JSON, tokens might exist
            serde_json::from_str::<serde_json::Value>(&contents).is_ok()
        }
        Err(_) => false,
    }
}

/// Delete OAuth tokens (for logout)
pub fn delete_oauth_tokens(token_cache_path: &Path) -> Result<()> {
    if token_cache_path.exists() {
        std::fs::remove_file(token_cache_path)?;
    }
    Ok(())
}
