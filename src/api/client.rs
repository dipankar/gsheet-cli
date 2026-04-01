//! Google Sheets API client wrapper

use crate::auth::AuthManager;
use crate::error::{Error, Result};
use tracing::{debug, info, instrument};
use google_sheets4::api::{
    BatchUpdateSpreadsheetRequest, BatchUpdateValuesRequest, ClearValuesRequest,
    Request as SheetRequest, Spreadsheet, ValueRange,
};
use google_sheets4::Sheets;
use google_sheets4::hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client as HyperClient;
use hyper_util::rt::TokioExecutor;

/// Type alias for the Sheets hub
pub type SheetsHub = Sheets<HttpsConnector<HttpConnector>>;

/// High-level client for Google Sheets operations
pub struct SheetsClient {
    hub: SheetsHub,
}

impl SheetsClient {
    /// Create a new SheetsClient from an AuthManager
    #[instrument(skip(auth_manager))]
    pub fn new(auth_manager: &AuthManager) -> Result<Self> {
        debug!("Creating new SheetsClient");
        let https = google_sheets4::hyper_rustls::HttpsConnectorBuilder::new()
            .with_native_roots()
            .map_err(|e| Error::Other(format!("Failed to load native TLS roots: {}", e)))?
            .https_or_http()
            .enable_http1()
            .enable_http2()
            .build();

        let client = HyperClient::builder(TokioExecutor::new()).build(https);

        // Use the authenticator directly - it's already the correct type
        let hub = Sheets::new(client, auth_manager.authenticator().clone());

        Ok(Self { hub })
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
        info!(spreadsheet_id, "Fetching spreadsheet metadata");
        let (_, spreadsheet) = self
            .hub
            .spreadsheets()
            .get(spreadsheet_id)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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

        let (_, spreadsheet) = call
            .include_grid_data(true)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

        Ok(spreadsheet)
    }

    // ==================
    // Value Operations
    // ==================

    /// Get values from a range
    #[instrument(skip(self))]
    pub async fn get_values(&self, spreadsheet_id: &str, range: &str) -> Result<ValueRange> {
        debug!(spreadsheet_id, range, "Fetching values from range");
        let (_, value_range) = self
            .hub
            .spreadsheets()
            .values_get(spreadsheet_id, range)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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

        let (_, response) = call
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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
        info!(spreadsheet_id, range, "Updating values in range");
        let value_range = ValueRange {
            range: Some(range.to_string()),
            values: Some(values),
            ..Default::default()
        };

        let (_, response) = self
            .hub
            .spreadsheets()
            .values_update(value_range, spreadsheet_id, range)
            .value_input_option("USER_ENTERED")
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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

        let (_, response) = self
            .hub
            .spreadsheets()
            .values_batch_update(request, spreadsheet_id)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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
        info!(spreadsheet_id, range, "Appending values to range");
        let value_range = ValueRange {
            range: Some(range.to_string()),
            values: Some(values),
            ..Default::default()
        };

        let (_, response) = self
            .hub
            .spreadsheets()
            .values_append(value_range, spreadsheet_id, range)
            .value_input_option("USER_ENTERED")
            .insert_data_option("INSERT_ROWS")
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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

        let (_, response) = self
            .hub
            .spreadsheets()
            .values_clear(request, spreadsheet_id, range)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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

        let (_, response) = self
            .hub
            .spreadsheets()
            .batch_update(request, spreadsheet_id)
            .doit()
            .await
            .map_err(|e| Error::api(-1, e.to_string()))?;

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
