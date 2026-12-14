//! Google Sheets API client wrapper

use super::http::{build_http_client, timed, RetryDelegate};
use crate::auth::AuthManager;
use crate::config::CacheConfig;
use crate::error::Result;
use google_sheets4::api::{
    BatchUpdateSpreadsheetRequest, BatchUpdateValuesRequest, ClearValuesRequest,
    Request as SheetRequest, Spreadsheet, ValueRange,
};
use google_sheets4::hyper_rustls::HttpsConnector;
use google_sheets4::Sheets;
use hyper_util::client::legacy::connect::HttpConnector;
use tracing::{debug, instrument};

/// Type alias for the Sheets hub
pub type SheetsHub = Sheets<HttpsConnector<HttpConnector>>;

/// High-level client for Google Sheets operations
pub struct SheetsClient {
    hub: SheetsHub,
    /// When set, local cache entries for a spreadsheet are invalidated after
    /// every successful write so the cache never silently holds stale data.
    cache: Option<CacheConfig>,
}

impl SheetsClient {
    /// Create a new SheetsClient from an AuthManager
    #[instrument(skip(auth_manager))]
    pub fn new(auth_manager: &AuthManager) -> Result<Self> {
        debug!("Creating new SheetsClient");
        let client = build_http_client()?;
        let hub = Sheets::new(client, auth_manager.authenticator().clone());
        Ok(Self { hub, cache: None })
    }

    /// Create a client with a static bearer token against a custom endpoint
    /// (e.g. a mock server in tests).
    #[allow(dead_code)] // used by the library API and tests
    pub fn with_token_and_base_url(token: String, base_url: &str) -> Result<Self> {
        let client = build_http_client()?;
        let mut hub = Sheets::new(client, token);
        let base = format!("{}/", base_url.trim_end_matches('/'));
        hub.root_url(base.clone());
        hub.base_url(base);
        Ok(Self { hub, cache: None })
    }

    /// Invalidate the local cache for a spreadsheet after each write.
    pub fn with_cache_invalidation(mut self, cache: &CacheConfig) -> Self {
        if cache.enabled {
            self.cache = Some(cache.clone());
        }
        self
    }

    fn after_write(&self, spreadsheet_id: &str) {
        if let Some(cfg) = &self.cache {
            crate::cache::invalidate_after_write(cfg, spreadsheet_id);
        }
    }

    /// Get the underlying Sheets hub for direct API access
    #[allow(dead_code)]
    pub fn hub(&self) -> &SheetsHub {
        &self.hub
    }

    // ==================
    // Spreadsheet Operations
    // ==================

    /// Get spreadsheet metadata and optionally data
    #[instrument(skip(self))]
    pub async fn get_spreadsheet(&self, spreadsheet_id: &str) -> Result<Spreadsheet> {
        debug!(spreadsheet_id, "Fetching spreadsheet metadata");
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .get(spreadsheet_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, spreadsheet) = dlg.finish(outcome)?;

        Ok(spreadsheet)
    }

    /// Get spreadsheet with specific ranges
    #[allow(dead_code)]
    pub async fn get_spreadsheet_with_ranges(
        &self,
        spreadsheet_id: &str,
        ranges: &[&str],
    ) -> Result<Spreadsheet> {
        let mut call = self.hub.spreadsheets().get(spreadsheet_id);

        for range in ranges {
            call = call.add_ranges(range);
        }

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(call.include_grid_data(true).delegate(&mut dlg).doit()).await;
        let (_, spreadsheet) = dlg.finish(outcome)?;

        Ok(spreadsheet)
    }

    // ==================
    // Value Operations
    // ==================

    /// Get values from a range
    #[instrument(skip(self))]
    pub async fn get_values(&self, spreadsheet_id: &str, range: &str) -> Result<ValueRange> {
        debug!(spreadsheet_id, range, "Fetching values from range");
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .values_get(spreadsheet_id, range)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, value_range) = dlg.finish(outcome)?;

        Ok(value_range)
    }

    /// Get values from multiple ranges
    #[allow(dead_code)]
    pub async fn batch_get_values(
        &self,
        spreadsheet_id: &str,
        ranges: &[&str],
    ) -> Result<Vec<ValueRange>> {
        let mut call = self.hub.spreadsheets().values_batch_get(spreadsheet_id);

        for range in ranges {
            call = call.add_ranges(range);
        }

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(call.delegate(&mut dlg).doit()).await;
        let (_, response) = dlg.finish(outcome)?;

        Ok(response.value_ranges.unwrap_or_default())
    }

    /// Update values in a range
    #[instrument(skip(self, values))]
    pub async fn update_values(
        &self,
        spreadsheet_id: &str,
        range: &str,
        values: Vec<Vec<serde_json::Value>>,
    ) -> Result<UpdateResult> {
        debug!(spreadsheet_id, range, "Updating values in range");
        let value_range = ValueRange {
            range: Some(range.to_string()),
            values: Some(values),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .values_update(value_range, spreadsheet_id, range)
                .value_input_option("USER_ENTERED")
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;
        self.after_write(spreadsheet_id);

        Ok(UpdateResult {
            updated_cells: response.updated_cells.unwrap_or(0) as usize,
            updated_rows: response.updated_rows.unwrap_or(0) as usize,
            updated_columns: response.updated_columns.unwrap_or(0) as usize,
            updated_range: response.updated_range,
        })
    }

    /// Batch update values in multiple ranges
    #[allow(dead_code)]
    pub async fn batch_update_values(
        &self,
        spreadsheet_id: &str,
        data: Vec<ValueRange>,
    ) -> Result<BatchUpdateResult> {
        let request = BatchUpdateValuesRequest {
            data: Some(data),
            value_input_option: Some("USER_ENTERED".to_string()),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .values_batch_update(request, spreadsheet_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;
        self.after_write(spreadsheet_id);

        Ok(BatchUpdateResult {
            total_updated_cells: response.total_updated_cells.unwrap_or(0) as usize,
            total_updated_rows: response.total_updated_rows.unwrap_or(0) as usize,
            total_updated_columns: response.total_updated_columns.unwrap_or(0) as usize,
            total_updated_sheets: response.total_updated_sheets.unwrap_or(0) as usize,
        })
    }

    /// Append values to a sheet
    #[instrument(skip(self, values))]
    pub async fn append_values(
        &self,
        spreadsheet_id: &str,
        range: &str,
        values: Vec<Vec<serde_json::Value>>,
    ) -> Result<AppendResult> {
        debug!(spreadsheet_id, range, "Appending values to range");
        let value_range = ValueRange {
            range: Some(range.to_string()),
            values: Some(values),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .values_append(value_range, spreadsheet_id, range)
                .value_input_option("USER_ENTERED")
                .insert_data_option("INSERT_ROWS")
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;
        self.after_write(spreadsheet_id);

        let updates = response.updates.unwrap_or_default();

        Ok(AppendResult {
            updated_cells: updates.updated_cells.unwrap_or(0) as usize,
            updated_rows: updates.updated_rows.unwrap_or(0) as usize,
            table_range: response.table_range,
        })
    }

    /// Clear values from a range
    pub async fn clear_values(&self, spreadsheet_id: &str, range: &str) -> Result<String> {
        let request = ClearValuesRequest::default();

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .values_clear(request, spreadsheet_id, range)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;
        self.after_write(spreadsheet_id);

        Ok(response.cleared_range.unwrap_or_default())
    }

    // ==================
    // Batch Update (for formatting, sheets, etc.)
    // ==================

    /// Execute a batch update with multiple requests
    pub async fn batch_update(
        &self,
        spreadsheet_id: &str,
        requests: Vec<SheetRequest>,
    ) -> Result<BatchUpdateResponse> {
        let request = BatchUpdateSpreadsheetRequest {
            requests: Some(requests),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .spreadsheets()
                .batch_update(request, spreadsheet_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;
        self.after_write(spreadsheet_id);

        Ok(BatchUpdateResponse {
            spreadsheet_id: response.spreadsheet_id.unwrap_or_default(),
            replies: response.replies.unwrap_or_default(),
        })
    }
}

/// Result of an update operation
#[derive(Debug)]
#[allow(dead_code)]
pub struct UpdateResult {
    pub updated_cells: usize,
    pub updated_rows: usize,
    pub updated_columns: usize,
    pub updated_range: Option<String>,
}

/// Result of a batch update values operation
#[derive(Debug)]
#[allow(dead_code)]
pub struct BatchUpdateResult {
    pub total_updated_cells: usize,
    pub total_updated_rows: usize,
    pub total_updated_columns: usize,
    pub total_updated_sheets: usize,
}

/// Result of an append operation
#[derive(Debug)]
#[allow(dead_code)]
pub struct AppendResult {
    pub updated_cells: usize,
    pub updated_rows: usize,
    pub table_range: Option<String>,
}

/// Result of a batch update (sheets/formatting) operation
#[derive(Debug)]
#[allow(dead_code)]
pub struct BatchUpdateResponse {
    pub spreadsheet_id: String,
    pub replies: Vec<google_sheets4::api::Response>,
}
