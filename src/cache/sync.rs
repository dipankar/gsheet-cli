//! Cache synchronization with Google Sheets

use crate::api::{SheetsClient, SpreadsheetInfo};
use crate::error::Result;
use chrono::Utc;
use std::time::Instant;

use super::db::CacheDb;
use super::schema::{CachedCell, CachedSheet, CachedSpreadsheet};

/// Helper to get current timestamp as ISO 8601 string
fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Result of a sync operation
#[derive(Debug)]
pub struct SyncResult {
    pub cells_synced: usize,
    pub sheets_synced: usize,
    pub duration_ms: u128,
    pub status: SyncStatus,
    pub error: Option<String>,
}

impl SyncResult {
    pub fn success(cells: usize, sheets: usize, duration: std::time::Duration) -> Self {
        Self {
            cells_synced: cells,
            sheets_synced: sheets,
            duration_ms: duration.as_millis(),
            status: SyncStatus::Success,
            error: None,
        }
    }

    pub fn failed(error: String, duration: std::time::Duration) -> Self {
        Self {
            cells_synced: 0,
            sheets_synced: 0,
            duration_ms: duration.as_millis(),
            status: SyncStatus::Failed,
            error: Some(error),
        }
    }
}

/// Sync operation status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SyncStatus {
    Success,
    Partial,
    Failed,
}

impl std::fmt::Display for SyncStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStatus::Success => write!(f, "SUCCESS"),
            SyncStatus::Partial => write!(f, "PARTIAL"),
            SyncStatus::Failed => write!(f, "FAILED"),
        }
    }
}

/// Cache synchronization manager
pub struct SyncManager<'a> {
    db: &'a CacheDb,
    client: &'a SheetsClient,
}

impl<'a> SyncManager<'a> {
    pub fn new(db: &'a CacheDb, client: &'a SheetsClient) -> Self {
        Self { db, client }
    }

    /// Pull data from Google Sheets to local cache
    pub async fn pull(&self, spreadsheet_id: &str) -> Result<SyncResult> {
        let start = Instant::now();

        // Fetch spreadsheet metadata
        let spreadsheet = match self.client.get_spreadsheet(spreadsheet_id).await {
            Ok(s) => s,
            Err(e) => return Ok(SyncResult::failed(e.to_string(), start.elapsed())),
        };

        let info = SpreadsheetInfo::from_spreadsheet(&spreadsheet);

        // Cache spreadsheet metadata
        let cached_spreadsheet = CachedSpreadsheet {
            id: info.id.clone(),
            title: info.title.clone(),
            locale: info.locale.clone(),
            time_zone: info.time_zone.clone(),
            last_synced_at: Some(now_iso()),
            etag: None,
        };
        self.db.upsert_spreadsheet(&cached_spreadsheet)?;

        // Cache sheet metadata
        let mut sheets_synced = 0;
        for sheet in &info.sheets {
            let cached_sheet = CachedSheet {
                spreadsheet_id: spreadsheet_id.to_string(),
                id: sheet.id,
                title: sheet.title.clone(),
                index: sheet.index,
                sheet_type: sheet.sheet_type.clone(),
                row_count: Some(sheet.row_count),
                column_count: Some(sheet.column_count),
                frozen_row_count: sheet.frozen_row_count,
                frozen_column_count: sheet.frozen_column_count,
                last_synced_at: Some(now_iso()),
            };
            self.db.upsert_sheet(&cached_sheet)?;
            sheets_synced += 1;
        }

        // Fetch and cache cell data for each sheet
        let mut cells_synced = 0;
        for sheet in &info.sheets {
            let range = format!("'{}'", sheet.title);
            match self.client.get_values(spreadsheet_id, &range).await {
                Ok(value_range) => {
                    if let Some(values) = value_range.values {
                        for (row_idx, row) in values.iter().enumerate() {
                            for (col_idx, value) in row.iter().enumerate() {
                                let cached_cell = CachedCell {
                                    spreadsheet_id: spreadsheet_id.to_string(),
                                    sheet_id: sheet.id,
                                    row: row_idx as i32,
                                    col: col_idx as i32,
                                    value: Some(value.clone()),
                                    formatted_value: None,
                                    formula: None,
                                    hyperlink: None,
                                    note: None,
                                    cached_at: now_iso(),
                                    is_dirty: false,
                                };
                                self.db.upsert_cell(&cached_cell)?;
                                cells_synced += 1;
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to fetch data for sheet '{}': {}", sheet.title, e);
                }
            }
        }

        Ok(SyncResult::success(
            cells_synced,
            sheets_synced,
            start.elapsed(),
        ))
    }

    /// Push local changes to Google Sheets
    pub async fn push(&self, spreadsheet_id: &str) -> Result<SyncResult> {
        let start = Instant::now();

        // Get all dirty cells
        let dirty_cells = self.db.get_dirty_cells(spreadsheet_id)?;

        if dirty_cells.is_empty() {
            return Ok(SyncResult {
                cells_synced: 0,
                sheets_synced: 0,
                duration_ms: start.elapsed().as_millis(),
                status: SyncStatus::Success,
                error: None,
            });
        }

        // Get sheet info to map sheet_id to title
        let sheets = self.db.get_sheets(spreadsheet_id)?;
        let sheet_titles: std::collections::HashMap<i32, String> =
            sheets.into_iter().map(|s| (s.id, s.title)).collect();

        // Group cells by sheet for batch updates
        let mut cells_by_sheet: std::collections::HashMap<i32, Vec<&CachedCell>> =
            std::collections::HashMap::new();
        for cell in &dirty_cells {
            cells_by_sheet.entry(cell.sheet_id).or_default().push(cell);
        }

        let mut cells_synced = 0;

        for (sheet_id, cells) in cells_by_sheet {
            let sheet_title = match sheet_titles.get(&sheet_id) {
                Some(title) => title,
                None => continue,
            };

            // Convert cells to value ranges for update
            for cell in cells {
                let range = format!(
                    "'{}'!{}{}",
                    sheet_title,
                    crate::api::types::CellRef::index_to_column(cell.col as u32),
                    cell.row + 1
                );

                let value = cell
                    .value
                    .clone()
                    .unwrap_or(serde_json::Value::String(String::new()));

                match self
                    .client
                    .update_values(spreadsheet_id, &range, vec![vec![value]])
                    .await
                {
                    Ok(_) => cells_synced += 1,
                    Err(e) => {
                        tracing::warn!("Failed to push cell at {}: {}", range, e);
                    }
                }
            }
        }

        // Clear dirty flags
        self.db.clear_dirty_flags(spreadsheet_id)?;

        Ok(SyncResult::success(cells_synced, 0, start.elapsed()))
    }

    /// Two-way sync: push local changes, then pull remote
    pub async fn sync(&self, spreadsheet_id: &str) -> Result<SyncResult> {
        let start = Instant::now();

        // Push first to avoid losing local changes
        let push_result = self.push(spreadsheet_id).await?;
        if push_result.status == SyncStatus::Failed {
            return Ok(push_result);
        }

        // Then pull to get latest remote data
        let pull_result = self.pull(spreadsheet_id).await?;

        Ok(SyncResult {
            cells_synced: push_result.cells_synced + pull_result.cells_synced,
            sheets_synced: pull_result.sheets_synced,
            duration_ms: start.elapsed().as_millis(),
            status: pull_result.status,
            error: pull_result.error,
        })
    }
}

/// Check if cache needs refresh based on TTL
#[allow(dead_code)]
pub fn needs_refresh(last_synced: Option<&str>, ttl_seconds: u64) -> bool {
    match last_synced {
        Some(ts) => match chrono::DateTime::parse_from_rfc3339(ts) {
            Ok(parsed) => {
                let now = Utc::now();
                let elapsed = now.signed_duration_since(parsed);
                elapsed.num_seconds() > ttl_seconds as i64
            }
            Err(_) => true,
        },
        None => true,
    }
}
