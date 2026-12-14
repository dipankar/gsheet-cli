//! Configuration structures for gsheet-cli

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::error::{ConfigError, Result};

/// Main application configuration
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AppConfig {
    /// Authentication settings
    pub auth: AuthConfig,

    /// Cache settings
    pub cache: CacheConfig,

    /// Output settings
    pub output: OutputConfig,

    /// Named spreadsheet profiles
    pub spreadsheets: HashMap<String, SpreadsheetProfile>,

    /// (file auth, env-derived auth) when an environment variable overrode the
    /// file's credentials; used so `save` never persists env-only settings.
    #[serde(skip)]
    env_auth_override: Option<(AuthConfig, AuthConfig)>,
}

impl AppConfig {
    /// Load configuration from file
    pub fn load(path: Option<&PathBuf>) -> Result<Self> {
        let config_path = match path {
            Some(p) => p.clone(),
            None => super::default_config_path()?,
        };

        let mut config: Self = if config_path.exists() {
            let settings = config::Config::builder()
                .add_source(config::File::from(config_path))
                .add_source(
                    config::Environment::with_prefix("GSHEET")
                        .separator("_")
                        .source(Some(config_env_vars())),
                )
                .build()
                .map_err(|e| ConfigError::Invalid(e.to_string()))?;

            settings
                .try_deserialize()
                .map_err(|e| ConfigError::Invalid(e.to_string()))?
        } else {
            Self::default()
        };

        config.apply_auth_env();
        Ok(config)
    }

    /// Credentials from the environment: `GSHEET_SERVICE_ACCOUNT_KEY` always
    /// selects service-account auth with that key file. The standard
    /// `GOOGLE_APPLICATION_CREDENTIALS` is used only when the config file sets
    /// up no credentials at all, so it never silently overrides a configured
    /// OAuth login.
    fn apply_auth_env(&mut self) {
        let non_empty = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let nothing_configured = self.auth.oauth_client_secret_path.is_none()
            && self.auth.service_account_key_path.is_none();
        let key = non_empty("GSHEET_SERVICE_ACCOUNT_KEY").or_else(|| {
            if nothing_configured {
                non_empty("GOOGLE_APPLICATION_CREDENTIALS")
            } else {
                None
            }
        });
        if let Some(key) = key {
            let file_auth = self.auth.clone();
            self.auth.method = AuthMethod::ServiceAccount;
            self.auth.service_account_key_path = Some(PathBuf::from(key));
            self.env_auth_override = Some((file_auth, self.auth.clone()));
        }
    }

    /// Save configuration to file
    pub fn save(&self, path: Option<&PathBuf>) -> Result<()> {
        let config_path = match path {
            Some(p) => p.clone(),
            None => super::default_config_path()?,
        };

        // Ensure parent directory exists
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Don't write credentials that only came from the environment.
        let mut to_write = self.clone();
        if let Some((file_auth, env_auth)) = &self.env_auth_override {
            if &self.auth == env_auth {
                to_write.auth = file_auth.clone();
            }
        }
        let toml =
            toml::to_string_pretty(&to_write).map_err(|e| ConfigError::Invalid(e.to_string()))?;

        write_private_file(&config_path, toml.as_bytes())?;
        Ok(())
    }

    /// Get a spreadsheet profile by name
    pub fn get_profile(&self, name: &str) -> Option<&SpreadsheetProfile> {
        self.spreadsheets.get(name)
    }

    /// Add or update a spreadsheet profile
    pub fn set_profile(&mut self, name: String, profile: SpreadsheetProfile) {
        self.spreadsheets.insert(name, profile);
    }

    /// Remove a spreadsheet profile
    pub fn remove_profile(&mut self, name: &str) -> Option<SpreadsheetProfile> {
        self.spreadsheets.remove(name)
    }
}

/// `GSHEET_*` variables that are CLI/runtime settings rather than config keys;
/// they must not be fed to the config-file deserializer (e.g. `GSHEET_OUTPUT`
/// would otherwise clash with the `[output]` table).
const NON_CONFIG_ENV: &[&str] = &[
    "GSHEET_OUTPUT",
    "GSHEET_SPREADSHEET",
    "GSHEET_PROFILE",
    "GSHEET_CONFIG",
    "GSHEET_MAX_RETRIES",
    "GSHEET_TIMEOUT_SECS",
    "GSHEET_SERVICE_ACCOUNT_KEY",
];

fn config_env_vars() -> config::Map<String, String> {
    std::env::vars()
        .filter(|(k, _)| k.starts_with("GSHEET_") && !NON_CONFIG_ENV.contains(&k.as_str()))
        .collect()
}

/// Write a file readable only by the owner (0600 on Unix).
pub fn write_private_file(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    f.write_all(contents)
}

/// Authentication method
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    /// OAuth 2.0 interactive flow
    #[default]
    OAuth,
    /// Service account with JSON key
    ServiceAccount,
}

/// Authentication configuration
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct AuthConfig {
    /// Authentication method to use
    pub method: AuthMethod,

    /// Path to OAuth client secrets JSON
    pub oauth_client_secret_path: Option<PathBuf>,

    /// Path to service account key JSON
    pub service_account_key_path: Option<PathBuf>,

    /// Path to store OAuth tokens
    pub token_cache_path: Option<PathBuf>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            method: AuthMethod::OAuth,
            oauth_client_secret_path: None,
            service_account_key_path: None,
            token_cache_path: None,
        }
    }
}

impl AuthConfig {
    /// Get the token cache path, using default if not set
    pub fn token_path(&self) -> Result<PathBuf> {
        match &self.token_cache_path {
            Some(p) => Ok(p.clone()),
            None => super::default_token_path(),
        }
    }
}

/// Cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CacheConfig {
    /// Whether caching is enabled
    pub enabled: bool,

    /// Path to the DuckDB database
    pub db_path: Option<PathBuf>,

    /// Cache TTL in seconds (default: 5 minutes)
    pub ttl_seconds: u64,

    /// Whether to auto-sync on startup
    pub auto_sync: bool,

    /// Maximum number of spreadsheets to cache
    pub max_cached_spreadsheets: usize,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            db_path: None,
            ttl_seconds: 300, // 5 minutes
            auto_sync: false,
            max_cached_spreadsheets: 100,
        }
    }
}

impl CacheConfig {
    /// Get the database path, using default if not set
    pub fn db_path(&self) -> Result<PathBuf> {
        match &self.db_path {
            Some(p) => Ok(p.clone()),
            None => super::default_cache_db_path(),
        }
    }
}

/// Output format settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct OutputConfig {
    /// Default output format
    pub format: OutputFormat,

    /// Whether to use colors
    pub color: ColorOption,

    /// Whether to show headers in table output
    pub show_headers: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::Table,
            color: ColorOption::Auto,
            show_headers: true,
        }
    }
}

/// Output format
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
    Csv,
}

/// Color output option
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ColorOption {
    #[default]
    Auto,
    Always,
    Never,
}

/// A named spreadsheet profile
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SpreadsheetProfile {
    /// Google Spreadsheet ID
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Default sheet/tab name within the spreadsheet
    pub default_sheet: Option<String>,

    /// Last sync timestamp
    pub last_synced: Option<DateTime<Utc>>,

    /// Custom notes about this spreadsheet
    pub notes: Option<String>,
}

#[allow(dead_code)]
impl SpreadsheetProfile {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            default_sheet: None,
            last_synced: None,
            notes: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_writes_owner_only_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        AppConfig::default().save(Some(&path)).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn non_config_env_vars_are_filtered() {
        assert!(NON_CONFIG_ENV.contains(&"GSHEET_OUTPUT"));
    }
}
