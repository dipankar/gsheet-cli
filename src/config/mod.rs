//! Configuration management for gsheet-cli

mod settings;

pub use settings::*;

use crate::error::{ConfigError, Result};
use directories::ProjectDirs;
use std::path::PathBuf;

/// Get the application's configuration directory
pub fn config_dir() -> Result<PathBuf> {
    ProjectDirs::from("com", "gsheet-cli", "gsheet-cli")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .ok_or_else(|| ConfigError::Invalid("Could not determine config directory".into()).into())
}

/// Get the application's data directory (for cache, tokens, etc.)
pub fn data_dir() -> Result<PathBuf> {
    ProjectDirs::from("com", "gsheet-cli", "gsheet-cli")
        .map(|dirs| dirs.data_dir().to_path_buf())
        .ok_or_else(|| ConfigError::Invalid("Could not determine data directory".into()).into())
}

/// Get the default config file path
pub fn default_config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

/// Get the default token cache path
pub fn default_token_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("tokens.json"))
}

/// Get the default DuckDB cache path
pub fn default_cache_db_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("cache.duckdb"))
}
