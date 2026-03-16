//! Configuration structures for gsheet-cli

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::error::{ConfigError, Result};

/// Main application configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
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
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auth: AuthConfig::default(),
            cache: CacheConfig::default(),
            output: OutputConfig::default(),
            spreadsheets: HashMap::new(),
        }
    }
}

impl AppConfig {
    /// Load configuration from file
    pub fn load(path: Option<&PathBuf>) -> Result<Self> {
        let config_path = match path {
            Some(p) => p.clone(),
            None => super::default_config_path()?,
        };

        if !config_path.exists() {
            return Ok(Self::default());
        }

        let settings = config::Config::builder()
            .add_source(config::File::from(config_path))
            .add_source(config::Environment::with_prefix("GSHEET").separator("_"))
            .build()
            .map_err(|e| ConfigError::Invalid(e.to_string()))?;

        settings
            .try_deserialize()
            .map_err(|e| ConfigError::Invalid(e.to_string()).into())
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

        let toml = toml::to_string_pretty(self)
            .map_err(|e| ConfigError::Invalid(e.to_string()))?;

        std::fs::write(&config_path, toml)?;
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

/// Authentication method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    /// OAuth 2.0 interactive flow
    OAuth,
    /// Service account with JSON key
    ServiceAccount,
}

impl Default for AuthMethod {
    fn default() -> Self {
        Self::OAuth
    }
}

/// Authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Table
    }
}

/// Color output option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ColorOption {
    Auto,
    Always,
    Never,
}

impl Default for ColorOption {
    fn default() -> Self {
        Self::Auto
    }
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

// Add toml dependency for serialization
fn _ensure_toml_dep() {
    // This is just to remind that we need toml in Cargo.toml
}
