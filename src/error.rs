//! Error types for gsheet-cli

use thiserror::Error;

/// Result type alias using our Error type
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for gsheet-cli
#[derive(Error, Debug)]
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

    pub fn rate_limit(retry_after_secs: u64) -> Self {
        Error::RateLimit { retry_after_secs }
    }
}
