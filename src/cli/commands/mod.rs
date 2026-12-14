//! CLI command implementations

pub mod auth;
pub mod cache;
pub mod cell;
pub mod chart;
pub mod completions;
pub mod config;
pub mod format;
pub mod pivot;
pub mod range;
pub mod script;
pub mod sheet;

use crate::api::SheetsClient;
use crate::auth::AuthManager;
use crate::cache::CacheDb;
use crate::cli::args::Cli;
use crate::config::AppConfig;
use crate::error::{Error, Result};

/// Helper to get the spreadsheet ID from CLI args or config
pub fn get_spreadsheet_id(cli: &Cli, config: &AppConfig) -> Result<String> {
    // First check direct spreadsheet ID
    if let Some(id) = &cli.spreadsheet {
        return Ok(id.clone());
    }

    // Then check profile
    if let Some(profile_name) = &cli.profile {
        if let Some(profile) = config.get_profile(profile_name) {
            return Ok(profile.id.clone());
        } else {
            return Err(crate::error::ConfigError::ProfileNotFound(profile_name.clone()).into());
        }
    }

    Err(Error::Usage(
        "No spreadsheet specified. Use -s <ID> or -p <profile>".into(),
    ))
}

/// Helper to create an authenticated SheetsClient
pub async fn create_client(config: &AppConfig) -> Result<SheetsClient> {
    let auth_manager = AuthManager::from_config(&config.auth).await?;
    Ok(SheetsClient::new(&auth_manager)?.with_cache_invalidation(&config.cache))
}

/// Helper to create a cache database
pub fn create_cache_db(config: &AppConfig) -> Result<CacheDb> {
    CacheDb::open(&config.cache)
}
