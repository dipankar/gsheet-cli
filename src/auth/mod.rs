//! Authentication module for gsheet-cli
//!
//! Supports both OAuth 2.0 (for interactive use) and Service Account (for automation).

mod credentials;
mod oauth;
mod service_account;

pub use credentials::*;
pub use oauth::*;
pub use service_account::*;

use crate::config::{AuthConfig, AuthMethod};
use crate::error::{AuthError, Result};

use async_trait::async_trait;
use tracing::{info, instrument};

// Use yup_oauth2 directly for full feature support (including service accounts)
use google_sheets4::hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;

/// Type alias for the authenticator type used by Google APIs
pub type GoogleAuthenticator =
    yup_oauth2::authenticator::Authenticator<HttpsConnector<HttpConnector>>;

/// Google API scopes required for Google Sheets and Apps Script
pub const SHEETS_SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/spreadsheets",
    "https://www.googleapis.com/auth/drive.readonly",
];

/// Google Apps Script API scopes for full project management
pub const SCRIPT_SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/script.projects",
    "https://www.googleapis.com/auth/script.deployments",
    "https://www.googleapis.com/auth/script.metrics",
    "https://www.googleapis.com/auth/script.processes",
];

/// All scopes needed by gsheet-cli
pub fn all_scopes() -> Vec<&'static str> {
    let mut scopes = SHEETS_SCOPES.to_vec();
    scopes.extend_from_slice(SCRIPT_SCOPES);
    scopes
}

/// Trait for authentication providers
#[async_trait]
#[allow(dead_code)]
pub trait AuthProvider: Send + Sync {
    /// Get an access token for API calls
    async fn get_token(&self) -> Result<String>;

    /// Get the authentication type
    fn auth_type(&self) -> AuthMethod;
}

/// Authentication manager that handles both OAuth and Service Account auth
#[allow(dead_code)]
pub struct AuthManager {
    authenticator: GoogleAuthenticator,
    auth_method: AuthMethod,
}

impl AuthManager {
    /// Create a new auth manager from configuration
    #[instrument(skip(config))]
    pub async fn from_config(config: &AuthConfig) -> Result<Self> {
        info!(method = ?config.method, "Initializing authentication");
        match config.method {
            AuthMethod::OAuth => {
                let client_secret_path =
                    config.oauth_client_secret_path.as_ref().ok_or_else(|| {
                        AuthError::InvalidOAuthConfig(
                            "OAuth client secret path not configured".into(),
                        )
                    })?;

                let token_path = config.token_path()?;
                // Regular commands (and the MCP server) must never start an
                // interactive browser flow: it would block and print to stdout.
                if !token_path.exists() {
                    return Err(AuthError::NotAuthenticated.into());
                }
                let authenticator =
                    create_oauth_authenticator_v2(client_secret_path, &token_path, false).await?;

                Ok(Self {
                    authenticator,
                    auth_method: AuthMethod::OAuth,
                })
            }
            AuthMethod::ServiceAccount => {
                let key_path = config.service_account_key_path.as_ref().ok_or_else(|| {
                    AuthError::InvalidServiceAccountKey(
                        "Service account key path not configured".into(),
                    )
                })?;

                let authenticator = create_service_account_authenticator_v2(key_path).await?;

                Ok(Self {
                    authenticator,
                    auth_method: AuthMethod::ServiceAccount,
                })
            }
        }
    }

    /// Create an OAuth authenticator (for login command)
    #[allow(dead_code)]
    pub async fn create_oauth(
        client_secret_path: &std::path::Path,
        token_path: &std::path::Path,
    ) -> Result<Self> {
        let authenticator =
            create_oauth_authenticator_v2(client_secret_path, token_path, true).await?;
        Ok(Self {
            authenticator,
            auth_method: AuthMethod::OAuth,
        })
    }

    /// Create a Service Account authenticator
    pub async fn create_service_account(key_path: &std::path::Path) -> Result<Self> {
        let authenticator = create_service_account_authenticator_v2(key_path).await?;
        Ok(Self {
            authenticator,
            auth_method: AuthMethod::ServiceAccount,
        })
    }

    /// Get the underlying authenticator for use with Google API clients
    pub fn authenticator(&self) -> &GoogleAuthenticator {
        &self.authenticator
    }

    /// Get the authentication method
    #[allow(dead_code)]
    pub fn method(&self) -> AuthMethod {
        self.auth_method
    }
}

#[async_trait]
impl AuthProvider for AuthManager {
    async fn get_token(&self) -> Result<String> {
        let scopes = all_scopes();

        let token = self
            .authenticator
            .token(&scopes)
            .await
            .map_err(|e| AuthError::TokenRefreshFailed(e.to_string()))?;

        token
            .token()
            .map(|t| t.to_string())
            .ok_or_else(|| AuthError::TokenRefreshFailed("No token available".into()).into())
    }

    fn auth_type(&self) -> AuthMethod {
        self.auth_method
    }
}

/// Create an OAuth 2.0 authenticator using the google-sheets4 re-exported types
/// Flow delegate for non-interactive use: refuses to start a browser flow.
///
/// yup-oauth2 falls back to the full installed flow when a refresh fails (for
/// example a revoked refresh token). Without this delegate that fallback would
/// print a URL to stdout and block waiting for a browser redirect, which breaks
/// scripts and the MCP stdio transport.
struct NonInteractiveFlow;

impl yup_oauth2::authenticator_delegate::InstalledFlowDelegate for NonInteractiveFlow {
    fn present_user_url<'a>(
        &'a self,
        _url: &'a str,
        _need_code: bool,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = std::result::Result<String, String>> + Send + 'a>,
    > {
        Box::pin(async {
            Err(
                "stored OAuth token is missing or could not be refreshed; run `gsheet auth login`"
                    .to_string(),
            )
        })
    }
}

/// Flow delegate for `gsheet auth login`: prints the consent URL on stderr so
/// stdout stays clean for the command result.
struct StderrFlow;

impl yup_oauth2::authenticator_delegate::InstalledFlowDelegate for StderrFlow {
    fn present_user_url<'a>(
        &'a self,
        url: &'a str,
        _need_code: bool,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = std::result::Result<String, String>> + Send + 'a>,
    > {
        Box::pin(async move {
            eprintln!(
                "Open this URL in your browser to authorize gsheet-cli:\n\n  {}\n",
                url
            );
            Ok(String::new())
        })
    }
}

/// Create an OAuth 2.0 authenticator. Tokens are persisted to
/// `token_cache_path` (yup-oauth2 creates the file with mode 0600; we also
/// tighten an existing file). `interactive` controls whether a browser flow may
/// be started when no usable token exists.
pub(crate) async fn create_oauth_authenticator_v2(
    client_secret_path: &std::path::Path,
    token_cache_path: &std::path::Path,
    interactive: bool,
) -> Result<GoogleAuthenticator> {
    let secret = yup_oauth2::read_application_secret(client_secret_path)
        .await
        .map_err(|e| {
            AuthError::InvalidOAuthConfig(format!(
                "Failed to read client secret from {:?}: {}",
                client_secret_path, e
            ))
        })?;

    if let Some(parent) = token_cache_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)?;
            // Only tighten a directory we created ourselves; never chmod an
            // existing user directory such as $HOME.
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
    }

    let delegate: Box<dyn yup_oauth2::authenticator_delegate::InstalledFlowDelegate> =
        if interactive {
            Box::new(StderrFlow)
        } else {
            Box::new(NonInteractiveFlow)
        };

    let auth = yup_oauth2::InstalledFlowAuthenticator::builder(
        secret,
        yup_oauth2::InstalledFlowReturnMethod::HTTPRedirect,
    )
    .persist_tokens_to_disk(token_cache_path)
    .flow_delegate(delegate)
    .build()
    .await
    .map_err(|e| AuthError::OAuth(format!("Failed to create authenticator: {}", e)))?;

    secure_token_file(token_cache_path);

    Ok(auth)
}

/// Secure token file permissions to 0600 (user read/write only)
///
/// This function sets restrictive permissions on token files to prevent
/// other users from reading sensitive OAuth tokens on shared systems.
#[cfg(unix)]
pub fn secure_token_file(token_path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    if token_path.exists() {
        let perms = std::fs::Permissions::from_mode(0o600);
        let _ = std::fs::set_permissions(token_path, perms);
    }
}

/// Secure token file permissions (no-op on non-Unix systems)
#[cfg(not(unix))]
pub fn secure_token_file(_token_path: &std::path::Path) {
    // No-op on non-Unix systems
}

/// Create a Service Account authenticator using the google-sheets4 re-exported types
async fn create_service_account_authenticator_v2(
    key_path: &std::path::Path,
) -> Result<GoogleAuthenticator> {
    let key = yup_oauth2::read_service_account_key(key_path)
        .await
        .map_err(|e| {
            AuthError::InvalidServiceAccountKey(format!(
                "Failed to read service account key from {:?}: {}",
                key_path, e
            ))
        })?;

    let auth = yup_oauth2::ServiceAccountAuthenticator::builder(key)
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
