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

    // Usage errors (bad arguments or input supplied by the caller)
    #[error("{0}")]
    Usage(String),

    // Network / transport errors (connection failures, timeouts)
    #[error("Network error: {0}")]
    Network(String),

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

/// Process exit codes (documented in the README).
pub mod exit_code {
    #[allow(dead_code)] // used by the library API and tests
    pub const OK: i32 = 0;
    pub const GENERAL: i32 = 1;
    pub const USAGE: i32 = 2;
    pub const AUTH: i32 = 3;
    pub const NOT_FOUND: i32 = 4;
    pub const RATE_LIMITED: i32 = 5;
    pub const NETWORK: i32 = 6;
}

impl Error {
    /// Deterministic process exit code for this error.
    pub fn exit_code(&self) -> i32 {
        use exit_code::*;
        match self {
            Error::Auth(_) | Error::Config(_) => AUTH,
            Error::Api { code, .. } => match *code {
                400 => USAGE,
                401 | 403 => AUTH,
                404 => NOT_FOUND,
                429 => RATE_LIMITED,
                _ => GENERAL,
            },
            Error::RateLimit { .. } => RATE_LIMITED,
            Error::SpreadsheetNotFound(_)
            | Error::SheetNotFound(_)
            | Error::ChartNotFound(_)
            | Error::VersionNotFound(_)
            | Error::DeploymentNotFound(_) => NOT_FOUND,
            Error::InvalidRange(_)
            | Error::InvalidCell(_)
            | Error::InvalidSpreadsheetId(_)
            | Error::InvalidColor(_)
            | Error::InvalidChartType(_)
            | Error::Json(_)
            | Error::Usage(_) => USAGE,
            Error::Network(_) => NETWORK,
            _ => GENERAL,
        }
    }

    /// Stable, machine-readable error code string.
    pub fn code(&self) -> &'static str {
        match self {
            Error::Auth(AuthError::NotAuthenticated) => "not_authenticated",
            Error::Auth(_) => "auth_error",
            Error::Config(_) => "config_error",
            Error::Api { code, .. } => match *code {
                400 => "invalid_argument",
                401 => "unauthenticated",
                403 => "permission_denied",
                404 => "not_found",
                429 => "rate_limited",
                500..=599 => "server_error",
                _ => "api_error",
            },
            Error::RateLimit { .. } => "rate_limited",
            Error::SpreadsheetNotFound(_)
            | Error::SheetNotFound(_)
            | Error::ChartNotFound(_)
            | Error::VersionNotFound(_)
            | Error::DeploymentNotFound(_) => "not_found",
            Error::InvalidRange(_) => "invalid_range",
            Error::InvalidCell(_) => "invalid_cell",
            Error::InvalidSpreadsheetId(_) => "invalid_spreadsheet_id",
            Error::InvalidColor(_) => "invalid_color",
            Error::InvalidChartType(_) => "invalid_chart_type",
            Error::Json(_) => "invalid_json",
            Error::Usage(_) => "usage_error",
            Error::Network(_) => "network_error",
            Error::Cache(_) => "cache_error",
            Error::Io(_) => "io_error",
            Error::Script(_) | Error::ScriptProject(_) => "script_error",
            Error::PivotTable(_) => "pivot_error",
            Error::Other(_) => "error",
        }
    }

    /// Optional remediation hint for humans and agents.
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            Error::Auth(_) => Some(
                "Run `gsheet auth login` (OAuth) or `gsheet auth login --service-account <key.json>`",
            ),
            Error::Config(_) => Some("Check the config file (`gsheet config show`) and profile names"),
            Error::Api { code, .. } => match *code {
                400 => Some("The API rejected the request; check the range (A1 notation) and arguments"),
                401 => Some("Credentials were rejected; run `gsheet auth login` again"),
                403 => Some(
                    "No access to this spreadsheet; share it with the authenticated account (for a service account, its client_email)",
                ),
                404 => Some("Check the spreadsheet ID and sheet name"),
                429 => Some("Sheets API quota exceeded after retries; wait a minute and retry, or lower the request rate"),
                500..=599 => Some("Google returned a server error; retry later"),
                _ => None,
            },
            Error::RateLimit { .. } => Some("Wait for the Retry-After period, then retry"),
            Error::Network(_) => Some("Check network connectivity; set GSHEET_TIMEOUT_SECS to allow longer requests"),
            Error::SheetNotFound(_) => Some("List sheets with `gsheet sheet list`"),
            Error::InvalidRange(_) | Error::InvalidCell(_) => {
                Some("Use A1 notation, e.g. A1, B2:D10 or 'My Sheet'!A1:C5")
            }
            Error::Usage(_) => Some("Run with --help for usage"),
            _ => None,
        }
    }

    /// The JSON error envelope printed on stderr in JSON mode.
    pub fn to_json(&self) -> serde_json::Value {
        let mut err = serde_json::json!({
            "code": self.code(),
            "message": self.to_string(),
        });
        if let Some(hint) = self.hint() {
            err["hint"] = serde_json::Value::String(hint.to_string());
        }
        if let Error::Api { code, .. } = self {
            err["http_status"] = serde_json::json!(code);
        }
        serde_json::json!({ "error": err })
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
    fn test_exit_codes_for_http_statuses() {
        assert_eq!(Error::api(400, "bad").exit_code(), 2);
        assert_eq!(Error::api(401, "x").exit_code(), 3);
        assert_eq!(Error::api(403, "x").exit_code(), 3);
        assert_eq!(Error::api(404, "x").exit_code(), 4);
        assert_eq!(Error::api(429, "x").exit_code(), 5);
        assert_eq!(Error::api(503, "x").exit_code(), 1);
        assert_eq!(Error::Network("reset".into()).exit_code(), 6);
        assert_eq!(Error::Usage("bad flag".into()).exit_code(), 2);
        assert_eq!(Error::Auth(AuthError::NotAuthenticated).exit_code(), 3);
        assert_eq!(Error::SheetNotFound("x".into()).exit_code(), 4);
        assert_eq!(Error::Other("x".into()).exit_code(), 1);
    }

    #[test]
    fn test_error_json_envelope() {
        let v = Error::api(404, "Requested entity was not found.").to_json();
        assert_eq!(v["error"]["code"], "not_found");
        assert_eq!(v["error"]["http_status"], 404);
        assert!(v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("not found"));
        assert!(v["error"]["hint"].is_string());

        let v = Error::Other("boom".into()).to_json();
        assert_eq!(v["error"]["code"], "error");
        assert!(v["error"].get("hint").is_none());
    }

    #[test]
    fn test_error_debug() {
        let err = Error::SheetNotFound("Sheet1".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("SheetNotFound"));
    }
}
