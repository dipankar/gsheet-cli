//! Service Account authentication for automation

use crate::error::{AuthError, Result};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use std::path::Path;
use yup_oauth2::authenticator::Authenticator;
use yup_oauth2::ServiceAccountAuthenticator;

/// Create a Service Account authenticator from a JSON key file
#[allow(dead_code)]
pub async fn create_service_account_authenticator(
    key_path: &Path,
) -> Result<Authenticator<HttpsConnector<HttpConnector>>> {
    // Read the service account key file
    let key = yup_oauth2::read_service_account_key(key_path)
        .await
        .map_err(|e| {
            AuthError::InvalidServiceAccountKey(format!(
                "Failed to read service account key from {:?}: {}",
                key_path, e
            ))
        })?;

    // Create the authenticator
    let auth = ServiceAccountAuthenticator::builder(key)
        .build()
        .await
        .map_err(|e| {
            AuthError::OAuth(format!(
                "Failed to create service account authenticator: {}",
                e
            ))
        })?;

    Ok(auth)
}

/// Validate a service account key file
pub fn validate_service_account_key(key_path: &Path) -> Result<ServiceAccountInfo> {
    let contents = std::fs::read_to_string(key_path).map_err(|e| {
        AuthError::InvalidServiceAccountKey(format!("Failed to read key file: {}", e))
    })?;

    let key: serde_json::Value = serde_json::from_str(&contents).map_err(|e| {
        AuthError::InvalidServiceAccountKey(format!("Invalid JSON in key file: {}", e))
    })?;

    // Extract key info
    let client_email = key
        .get("client_email")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            AuthError::InvalidServiceAccountKey("Missing client_email in key file".into())
        })?;

    let project_id = key
        .get("project_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            AuthError::InvalidServiceAccountKey("Missing project_id in key file".into())
        })?;

    // Verify private key exists
    if key.get("private_key").and_then(|v| v.as_str()).is_none() {
        return Err(
            AuthError::InvalidServiceAccountKey("Missing private_key in key file".into()).into(),
        );
    }

    Ok(ServiceAccountInfo {
        client_email: client_email.to_string(),
        project_id: project_id.to_string(),
    })
}

/// Information about a service account
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ServiceAccountInfo {
    pub client_email: String,
    pub project_id: String,
}
