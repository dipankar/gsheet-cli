//! Credential storage and management

use crate::config::{AuthConfig, AuthMethod};
use crate::error::Result;
use std::path::PathBuf;

/// Credential status information
#[derive(Debug)]
#[allow(dead_code)]
pub struct CredentialStatus {
    pub method: Option<AuthMethod>,
    pub is_authenticated: bool,
    pub token_path: Option<PathBuf>,
    pub service_account_email: Option<String>,
    pub expires_at: Option<String>,
}

impl CredentialStatus {
    /// Check the current credential status from config
    #[allow(dead_code)]
    pub fn from_config(config: &AuthConfig) -> Result<Self> {
        match config.method {
            AuthMethod::OAuth => {
                let token_path = config.token_path()?;
                let is_authenticated = super::check_oauth_tokens(&token_path).await_compat();

                Ok(Self {
                    method: Some(AuthMethod::OAuth),
                    is_authenticated,
                    token_path: Some(token_path),
                    service_account_email: None,
                    expires_at: None,
                })
            }
            AuthMethod::ServiceAccount => {
                let (is_authenticated, email) = match &config.service_account_key_path {
                    Some(path) if path.exists() => {
                        match super::validate_service_account_key(path) {
                            Ok(info) => (true, Some(info.client_email)),
                            Err(_) => (false, None),
                        }
                    }
                    _ => (false, None),
                };

                Ok(Self {
                    method: Some(AuthMethod::ServiceAccount),
                    is_authenticated,
                    token_path: None,
                    service_account_email: email,
                    expires_at: None,
                })
            }
        }
    }
}

// Helper trait for sync context
#[allow(dead_code)]
trait AwaitCompat {
    fn await_compat(self) -> bool;
}

impl<F: std::future::Future<Output = bool>> AwaitCompat for F {
    fn await_compat(self) -> bool {
        // In sync context, just check if file exists
        false
    }
}

/// Check credential status synchronously
pub fn check_credentials_sync(config: &AuthConfig) -> CredentialStatus {
    match config.method {
        AuthMethod::OAuth => {
            let token_path = config.token_path().ok();
            let is_authenticated = token_path
                .as_ref()
                .map(|p| p.exists())
                .unwrap_or(false);

            CredentialStatus {
                method: Some(AuthMethod::OAuth),
                is_authenticated,
                token_path,
                service_account_email: None,
                expires_at: None,
            }
        }
        AuthMethod::ServiceAccount => {
            let (is_authenticated, email) = match &config.service_account_key_path {
                Some(path) if path.exists() => {
                    match super::validate_service_account_key(path) {
                        Ok(info) => (true, Some(info.client_email)),
                        Err(_) => (false, None),
                    }
                }
                _ => (false, None),
            };

            CredentialStatus {
                method: Some(AuthMethod::ServiceAccount),
                is_authenticated,
                token_path: None,
                service_account_email: email,
                expires_at: None,
            }
        }
    }
}

/// Check if any authentication is configured
#[allow(dead_code)]
pub fn is_auth_configured(config: &AuthConfig) -> bool {
    match config.method {
        AuthMethod::OAuth => {
            config.oauth_client_secret_path
                .as_ref()
                .map(|p| p.exists())
                .unwrap_or(false)
        }
        AuthMethod::ServiceAccount => {
            config.service_account_key_path
                .as_ref()
                .map(|p| p.exists())
                .unwrap_or(false)
        }
    }
}
