//! OAuth 2.0 authentication for interactive use

use crate::error::{AuthError, Result};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use std::path::Path;
use yup_oauth2::authenticator::Authenticator;
use yup_oauth2::{InstalledFlowAuthenticator, InstalledFlowReturnMethod};

/// Create an OAuth 2.0 authenticator using installed application flow
pub async fn create_oauth_authenticator(
    client_secret_path: &Path,
    token_cache_path: &Path,
) -> Result<Authenticator<HttpsConnector<HttpConnector>>> {
    // Read the client secret file
    let secret = yup_oauth2::read_application_secret(client_secret_path)
        .await
        .map_err(|e| {
            AuthError::InvalidOAuthConfig(format!(
                "Failed to read client secret from {:?}: {}",
                client_secret_path, e
            ))
        })?;

    // Ensure token cache directory exists
    if let Some(parent) = token_cache_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Create the authenticator
    let auth = InstalledFlowAuthenticator::builder(secret, InstalledFlowReturnMethod::HTTPRedirect)
        .persist_tokens_to_disk(token_cache_path)
        .build()
        .await
        .map_err(|e| AuthError::OAuth(format!("Failed to create authenticator: {}", e)))?;

    Ok(auth)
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
