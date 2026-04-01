//! Error types for gsheet-cli

use thiserror::Error;

/// Result type alias using our Error type
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for gsheet-cli
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum Error {
    // Authentication errors
    #[error("Authentication error: {0}")]
    Auth(#[from] AuthError),

    // API errors
    #[error("Google Sheets API error: {message}")]
    Api { code: i32, message: String },

    #[error("Rate limit exceeded. Retry after {retry_after_secs} seconds")]
    RateLimit { retry_after_secs: u64 },

    #[error("Spreadsheet not found: {0}")]
    SpreadsheetNotFound(String),

    #[error("Sheet not found: {0}")]
    SheetNotFound(String),

    // Cache errors
    #[error("Cache error: {0}")]
    Cache(#[from] CacheError),

    // Validation errors
    #[error("Invalid range: {0}")]
    InvalidRange(String),

    #[error("Invalid cell reference: {0}")]
    InvalidCell(String),

    #[error("Invalid spreadsheet ID: {0}")]
    InvalidSpreadsheetId(String),

    #[error("Invalid color format: {0}. Expected hex format like #RRGGBB")]
    InvalidColor(String),

    // Configuration errors
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    // Script errors
    #[error("Apps Script execution failed: {0}")]
    Script(String),

    #[error("Script project error: {0}")]
    ScriptProject(String),

    #[error("Script version not found: {0}")]
    VersionNotFound(String),

    #[error("Script deployment not found: {0}")]
    DeploymentNotFound(String),

    // Pivot table errors
    #[error("Pivot table error: {0}")]
    PivotTable(String),

    // Chart errors
    #[error("Chart not found: {0}")]
    ChartNotFound(i32),

    #[error("Invalid chart type: {0}")]
    InvalidChartType(String),

    // IO errors
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    // JSON errors
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    // Generic errors
    #[error("{0}")]
    Other(String),
}

/// Authentication-specific errors
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum AuthError {
    #[error("Not authenticated. Run 'gsheet auth login' first")]
    NotAuthenticated,

    #[error("Token expired and refresh failed: {0}")]
    TokenRefreshFailed(String),

    #[error("Invalid service account key: {0}")]
    InvalidServiceAccountKey(String),

    #[error("OAuth flow cancelled by user")]
    OAuthCancelled,

    #[error("Invalid OAuth client configuration: {0}")]
    InvalidOAuthConfig(String),

    #[error("Failed to open browser for authentication: {0}")]
    BrowserOpenFailed(String),

    #[error("Authentication timeout")]
    Timeout,

    #[error("OAuth error: {0}")]
    OAuth(String),
}

/// Cache-specific errors
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum CacheError {
    #[error("Database error: {0}")]
    Database(String),

    #[error("Cache not initialized")]
    NotInitialized,

    #[error("Cache corrupted: {0}")]
    Corrupted(String),

    #[error("Sync failed: {0}")]
    SyncFailed(String),

    #[error("Data not found in cache: {0}")]
    NotFound(String),
}

/// Configuration-specific errors
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum ConfigError {
    #[error("Configuration file not found: {0}")]
    FileNotFound(String),

    #[error("Invalid configuration: {0}")]
    Invalid(String),

    #[error("Profile not found: {0}")]
    ProfileNotFound(String),

    #[error("Missing required field: {0}")]
    MissingField(String),
}

// Implement From for DuckDB errors
impl From<duckdb::Error> for Error {
    fn from(err: duckdb::Error) -> Self {
        Error::Cache(CacheError::Database(err.to_string()))
    }
}

impl From<duckdb::Error> for CacheError {
    fn from(err: duckdb::Error) -> Self {
        CacheError::Database(err.to_string())
    }
}

// Helper to convert yup-oauth2 errors
impl Error {
    #[allow(dead_code)]
    pub fn oauth<E: std::fmt::Display>(err: E) -> Self {
        Error::Auth(AuthError::OAuth(err.to_string()))
    }
}

// Helper to create API errors from Google API responses
impl Error {
    pub fn api(code: i32, message: impl Into<String>) -> Self {
        Error::Api {
            code,
            message: message.into(),
        }
    }

    #[allow(dead_code)]
    pub fn rate_limit(retry_after_secs: u64) -> Self {
        Error::RateLimit { retry_after_secs }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_api() {
        let err = Error::api(404, "Not found");
        assert!(format!("{}", err).contains("Not found"));
    }

    #[test]
    fn test_error_rate_limit() {
        let err = Error::rate_limit(60);
        let msg = format!("{}", err);
        assert!(msg.contains("60"));
        assert!(msg.contains("seconds"));
    }

    #[test]
    fn test_error_oauth() {
        let err = Error::oauth("test oauth error");
        let msg = format!("{}", err);
        assert!(msg.contains("test oauth error"));
    }

    #[test]
    fn test_error_other() {
        let err = Error::Other("custom error".to_string());
        assert_eq!(format!("{}", err), "custom error");
    }

    #[test]
    fn test_auth_error_display() {
        let err = AuthError::NotAuthenticated;
        assert!(format!("{}", err).contains("gsheet auth login"));

        let err = AuthError::TokenRefreshFailed("expired".to_string());
        assert!(format!("{}", err).contains("expired"));
    }

    #[test]
    fn test_cache_error_display() {
        let err = CacheError::Database("connection failed".to_string());
        assert!(format!("{}", err).contains("connection failed"));

        let err = CacheError::NotInitialized;
        assert!(format!("{}", err).contains("not initialized"));
    }

    #[test]
    fn test_config_error_display() {
        let err = ConfigError::FileNotFound("/path/to/config".to_string());
        assert!(format!("{}", err).contains("/path/to/config"));

        let err = ConfigError::ProfileNotFound("default".to_string());
        assert!(format!("{}", err).contains("default"));
    }

    #[test]
    fn test_error_from_auth_error() {
        let auth_err = AuthError::NotAuthenticated;
        let err: Error = auth_err.into();
        assert!(matches!(err, Error::Auth(_)));
    }

    #[test]
    fn test_error_from_cache_error() {
        let cache_err = CacheError::NotInitialized;
        let err: Error = cache_err.into();
        assert!(matches!(err, Error::Cache(_)));
    }

    #[test]
    fn test_error_from_config_error() {
        let config_err = ConfigError::Invalid("bad config".to_string());
        let err: Error = config_err.into();
        assert!(matches!(err, Error::Config(_)));
    }

    #[test]
    fn test_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
    }

    #[test]
    fn test_error_debug() {
        let err = Error::SheetNotFound("Sheet1".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("SheetNotFound"));
    }
}
