//! Shared HTTP plumbing for the Google API hubs: connection setup with
//! timeouts, retry/backoff on quota and transient errors, and mapping of
//! Google API errors onto [`crate::error::Error`].
//!
//! Retry policy:
//! - `429 Too Many Requests` (and the legacy `403 rateLimitExceeded`) is retried
//!   for every method: Google rejects the request before doing any work, so it is
//!   safe even for non-idempotent writes.
//! - `502`, `503`, `504` and connection errors after the request was sent are
//!   retried only for idempotent calls (reads, `values.update`, `values.clear`,
//!   `values.batchUpdate`).
//! - Connection-establishment failures (nothing was sent) are retried for all calls.
//! - The `Retry-After` header is honoured (seconds form); otherwise exponential
//!   backoff with jitter is used.

use crate::error::{AuthError, Error, Result};
use google_sheets4::common::{self, Retry};
use google_sheets4::hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client as HyperClient;
use hyper_util::rt::TokioExecutor;
use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The legacy hyper client type both hubs are built on.
pub type GoogleHttpClient = HyperClient<HttpsConnector<HttpConnector>, common::Body>;

/// Default number of retries after the first attempt.
pub const DEFAULT_MAX_RETRIES: u32 = 4;
/// Default overall per-call timeout (includes retries and backoff).
pub const DEFAULT_TIMEOUT_SECS: u64 = 120;
/// TCP connect timeout.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Upper bound for a single backoff sleep (also caps `Retry-After`).
pub const MAX_BACKOFF: Duration = Duration::from_secs(60);

fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok())
}

/// Maximum retries, overridable with `GSHEET_MAX_RETRIES`.
pub fn max_retries() -> u32 {
    env_u64("GSHEET_MAX_RETRIES")
        .map(|v| v.min(10) as u32)
        .unwrap_or(DEFAULT_MAX_RETRIES)
}

/// Overall per-call timeout, overridable with `GSHEET_TIMEOUT_SECS`.
pub fn call_timeout() -> Duration {
    Duration::from_secs(
        env_u64("GSHEET_TIMEOUT_SECS")
            .filter(|v| *v > 0)
            .unwrap_or(DEFAULT_TIMEOUT_SECS),
    )
}

/// Build the HTTPS client used by the Sheets and Apps Script hubs.
pub fn build_http_client() -> Result<GoogleHttpClient> {
    let mut http = HttpConnector::new();
    http.enforce_http(false);
    http.set_connect_timeout(Some(CONNECT_TIMEOUT));

    let https = google_sheets4::hyper_rustls::HttpsConnectorBuilder::new()
        .with_native_roots()
        .map_err(|e| Error::Other(format!("Failed to load native TLS roots: {}", e)))?
        .https_or_http()
        .enable_http1()
        .enable_http2()
        .wrap_connector(http);

    Ok(HyperClient::builder(TokioExecutor::new()).build(https))
}

/// Whether repeating a call could apply its effect twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idempotency {
    /// Reads and "set to this value" writes.
    Idempotent,
    /// Appends, structural batch updates, creates, script runs.
    NonIdempotent,
}

/// A `google_apis_common::Delegate` that implements the retry policy and
/// remembers the last HTTP status / `Retry-After` for error reporting.
pub struct RetryDelegate {
    idempotency: Idempotency,
    max_retries: u32,
    base_delay: Duration,
    attempts: u32,
    last_status: Option<u16>,
    last_retry_after: Option<Duration>,
}

impl RetryDelegate {
    pub fn new(idempotency: Idempotency) -> Self {
        Self {
            idempotency,
            max_retries: max_retries(),
            base_delay: Duration::from_millis(500),
            attempts: 0,
            last_status: None,
            last_retry_after: None,
        }
    }

    pub fn idempotent() -> Self {
        Self::new(Idempotency::Idempotent)
    }

    pub fn non_idempotent() -> Self {
        Self::new(Idempotency::NonIdempotent)
    }

    /// Override retry limits (used by tests to keep them fast).
    #[allow(dead_code)] // used by the library API and tests
    pub fn with_limits(mut self, max_retries: u32, base_delay: Duration) -> Self {
        self.max_retries = max_retries;
        self.base_delay = base_delay;
        self
    }

    /// Number of retries performed so far.
    #[allow(dead_code)] // used by the library API and tests
    pub fn retries(&self) -> u32 {
        self.attempts
    }

    fn backoff(&self) -> Duration {
        // base * 2^attempt, capped, plus up to 50% jitter.
        let exp = self
            .base_delay
            .saturating_mul(1u32 << self.attempts.min(16))
            .min(MAX_BACKOFF);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let jitter_ms = (exp.as_millis() as u64 / 2).max(1);
        exp + Duration::from_millis(nanos as u64 % jitter_ms)
    }

    fn schedule_retry(&mut self, reason: &str) -> Retry {
        if self.attempts >= self.max_retries {
            return Retry::Abort;
        }
        let delay = self
            .last_retry_after
            .map(|d| d.min(MAX_BACKOFF))
            .unwrap_or_else(|| self.backoff());
        self.attempts += 1;
        tracing::warn!(
            "{}; retrying in {:.1}s (attempt {}/{})",
            reason,
            delay.as_secs_f32(),
            self.attempts,
            self.max_retries
        );
        Retry::After(delay)
    }

    /// Turn the outcome of a hub call into our `Result`, mapping errors.
    pub fn finish<T>(
        &self,
        outcome: std::result::Result<
            std::result::Result<T, common::Error>,
            tokio::time::error::Elapsed,
        >,
    ) -> Result<T> {
        match outcome {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => Err(map_google_error(e, self.last_status, self.last_retry_after)),
            Err(_) => Err(Error::Network(format!(
                "request timed out after {}s",
                call_timeout().as_secs()
            ))),
        }
    }
}

fn is_rate_limit_403(err: Option<&serde_json::Value>) -> bool {
    let Some(err) = err else { return false };
    let reasons = err
        .pointer("/error/errors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    reasons.iter().any(|r| {
        matches!(
            r.get("reason").and_then(|v| v.as_str()),
            Some("rateLimitExceeded") | Some("userRateLimitExceeded")
        )
    }) || err.pointer("/error/status").and_then(|v| v.as_str()) == Some("RESOURCE_EXHAUSTED")
}

/// Parse a `Retry-After` header value given in seconds.
pub fn parse_retry_after(value: &str) -> Option<Duration> {
    value.trim().parse::<u64>().ok().map(Duration::from_secs)
}

impl common::Delegate for RetryDelegate {
    fn http_error(&mut self, err: &hyper_util::client::legacy::Error) -> Retry {
        self.last_status = None;
        self.last_retry_after = None;
        // A connect error means nothing was sent, so any call can be retried.
        if err.is_connect() || self.idempotency == Idempotency::Idempotent {
            self.schedule_retry(&format!("connection error ({})", err))
        } else {
            Retry::Abort
        }
    }

    fn http_failure(&mut self, resp: &common::Response, err: Option<&serde_json::Value>) -> Retry {
        let status = resp.status().as_u16();
        self.last_status = Some(status);
        self.last_retry_after = resp
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(parse_retry_after);

        let rate_limited = status == 429 || (status == 403 && is_rate_limit_403(err));
        if rate_limited {
            self.last_status = Some(429);
            return self.schedule_retry("Sheets API rate limit/quota exceeded (429)");
        }
        if matches!(status, 502..=504) && self.idempotency == Idempotency::Idempotent {
            return self.schedule_retry(&format!("server error {}", status));
        }
        Retry::Abort
    }
}

/// Run a hub call future with the overall timeout.
pub async fn timed<F: Future>(
    fut: F,
) -> std::result::Result<F::Output, tokio::time::error::Elapsed> {
    tokio::time::timeout(call_timeout(), fut).await
}

/// Map a `google_apis_common::Error` onto our error type.
pub fn map_google_error(
    err: common::Error,
    last_status: Option<u16>,
    retry_after: Option<Duration>,
) -> Error {
    match err {
        common::Error::BadRequest(value) => {
            let status = value
                .pointer("/error/code")
                .and_then(|v| v.as_i64())
                .map(|c| c as u16)
                .or(last_status)
                .unwrap_or(400);
            // A 403 that was really a rate limit is reported as 429.
            let status = if last_status == Some(429) {
                429
            } else {
                status
            };
            let message = value
                .pointer("/error/message")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| value.to_string());
            status_error(status, message, retry_after)
        }
        common::Error::Failure(resp) => {
            let status = resp.status().as_u16();
            let reason = resp
                .status()
                .canonical_reason()
                .unwrap_or("HTTP error")
                .to_string();
            status_error(status, reason, retry_after)
        }
        common::Error::HttpError(e) => Error::Network(e.to_string()),
        common::Error::Io(e) => Error::Network(e.to_string()),
        common::Error::MissingToken(e) => Error::Auth(AuthError::TokenRefreshFailed(e.to_string())),
        common::Error::MissingAPIKey => Error::Auth(AuthError::NotAuthenticated),
        other => Error::api(-1, other.to_string().trim().to_string()),
    }
}

fn status_error(status: u16, message: String, retry_after: Option<Duration>) -> Error {
    if status == 429 {
        if let Some(d) = retry_after {
            return Error::RateLimit {
                retry_after_secs: d.as_secs(),
            };
        }
    }
    Error::api(status as i32, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_seconds() {
        assert_eq!(parse_retry_after("7"), Some(Duration::from_secs(7)));
        assert_eq!(parse_retry_after(" 0 "), Some(Duration::from_secs(0)));
        assert_eq!(parse_retry_after("Wed, 21 Oct 2015 07:28:00 GMT"), None);
    }

    #[test]
    fn backoff_grows_and_is_capped() {
        let mut d = RetryDelegate::idempotent().with_limits(20, Duration::from_millis(100));
        let first = d.backoff();
        assert!(first >= Duration::from_millis(100) && first < Duration::from_millis(151));
        d.attempts = 3;
        let later = d.backoff();
        assert!(later >= Duration::from_millis(800));
        d.attempts = 16;
        assert!(d.backoff() <= MAX_BACKOFF + MAX_BACKOFF / 2);
    }

    #[test]
    fn stops_after_max_retries() {
        let mut d = RetryDelegate::idempotent().with_limits(2, Duration::from_millis(1));
        assert!(matches!(d.schedule_retry("x"), Retry::After(_)));
        assert!(matches!(d.schedule_retry("x"), Retry::After(_)));
        assert!(matches!(d.schedule_retry("x"), Retry::Abort));
        assert_eq!(d.retries(), 2);
    }

    #[test]
    fn maps_bad_request_status() {
        let v = serde_json::json!({"error": {"code": 404, "message": "Requested entity was not found.", "status": "NOT_FOUND"}});
        let e = map_google_error(common::Error::BadRequest(v), Some(404), None);
        assert_eq!(e.exit_code(), 4);
        assert!(e.to_string().contains("not found"));

        let v = serde_json::json!({"error": {"code": 429, "message": "Quota exceeded", "status": "RESOURCE_EXHAUSTED"}});
        let e = map_google_error(
            common::Error::BadRequest(v),
            Some(429),
            Some(Duration::from_secs(30)),
        );
        assert!(matches!(
            e,
            Error::RateLimit {
                retry_after_secs: 30
            }
        ));
        assert_eq!(e.exit_code(), 5);
    }

    #[test]
    fn detects_legacy_403_rate_limit() {
        let v = serde_json::json!({"error": {"code": 403, "errors": [{"reason": "userRateLimitExceeded"}]}});
        assert!(is_rate_limit_403(Some(&v)));
        let v = serde_json::json!({"error": {"code": 403, "status": "PERMISSION_DENIED"}});
        assert!(!is_rate_limit_403(Some(&v)));
    }
}
