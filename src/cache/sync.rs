//! Cache synchronization with Google Sheets

use crate::api::{SheetsClient, SpreadsheetInfo};
use crate::error::Result;
use chrono::Utc;
use std::collections::{HashMap, HashSet};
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

    #[allow(dead_code)] // used by the library API and tests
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

    /// Pull data from Google Sheets to local cache.
    ///
    /// The cached copy of the spreadsheet is replaced, not merged: cells that
    /// were cleared remotely and sheets that were deleted remotely are removed
    /// from the cache. Locally modified (dirty) cells are left untouched so a
    /// later `push` does not lose them. All sheet values are fetched with a
    /// single `values.batchGet` call to keep quota usage low.
    pub async fn pull(&self, spreadsheet_id: &str) -> Result<SyncResult> {
        let start = Instant::now();

        // Errors here (auth, 404, quota, network) propagate so callers get a
        // proper exit code instead of a "FAILED" status with exit 0.
        let spreadsheet = self.client.get_spreadsheet(spreadsheet_id).await?;
        let info = SpreadsheetInfo::from_spreadsheet(&spreadsheet);

        let ranges: Vec<String> = info
            .sheets
            .iter()
            .map(|s| quote_sheet_title(&s.title))
            .collect();
        let range_refs: Vec<&str> = ranges.iter().map(|s| s.as_str()).collect();
        let (value_ranges, fetch_error) = if range_refs.is_empty() {
            (Vec::new(), None)
        } else {
            match self
                .client
                .batch_get_values(spreadsheet_id, &range_refs)
                .await
            {
                Ok(v) => (v, None),
                Err(e) => (Vec::new(), Some(e.to_string())),
            }
        };

        let dirty: HashSet<(i32, i32, i32)> = self
            .db
            .get_dirty_cells(spreadsheet_id)?
            .into_iter()
            .map(|c| (c.sheet_id, c.row, c.col))
            .collect();

        self.db.begin_transaction()?;
        let outcome = self.write_snapshot(
            spreadsheet_id,
            &info,
            &value_ranges,
            &dirty,
            fetch_error.is_none(),
        );
        match outcome {
            Ok((cells_synced, sheets_synced)) => {
                self.db.commit()?;
                let mut result = SyncResult::success(cells_synced, sheets_synced, start.elapsed());
                if let Some(err) = fetch_error {
                    result.status = SyncStatus::Partial;
                    result.error = Some(format!(
                        "sheet metadata cached but cell values could not be fetched (cached values removed): {}",
                        err
                    ));
                }
                Ok(result)
            }
            Err(e) => {
                let _ = self.db.rollback();
                Err(e)
            }
        }
    }

    fn write_snapshot(
        &self,
        spreadsheet_id: &str,
        info: &SpreadsheetInfo,
        value_ranges: &[google_sheets4::api::ValueRange],
        dirty: &HashSet<(i32, i32, i32)>,
        values_ok: bool,
    ) -> Result<(usize, usize)> {
        let synced_at = now_iso();
        self.db.upsert_spreadsheet(&CachedSpreadsheet {
            id: info.id.clone(),
            title: info.title.clone(),
            locale: info.locale.clone(),
            time_zone: info.time_zone.clone(),
            // Only a complete snapshot counts as "synced".
            last_synced_at: if values_ok {
                Some(synced_at.clone())
            } else {
                None
            },
            etag: None,
        })?;

        // Drop sheets that no longer exist remotely (and their clean cells).
        let remote_ids: HashSet<i32> = info.sheets.iter().map(|s| s.id).collect();
        for cached in self.db.get_sheets(spreadsheet_id)? {
            if !remote_ids.contains(&cached.id) {
                self.db
                    .delete_clean_sheet_cells(spreadsheet_id, cached.id)?;
                self.db.delete_sheet_row(spreadsheet_id, cached.id)?;
            }
        }

        let mut sheets_synced = 0;
        let mut cells_synced = 0;
        for (idx, sheet) in info.sheets.iter().enumerate() {
            self.db.upsert_sheet(&CachedSheet {
                spreadsheet_id: spreadsheet_id.to_string(),
                id: sheet.id,
                title: sheet.title.clone(),
                index: sheet.index,
                sheet_type: sheet.sheet_type.clone(),
                row_count: Some(sheet.row_count),
                column_count: Some(sheet.column_count),
                frozen_row_count: sheet.frozen_row_count,
                frozen_column_count: sheet.frozen_column_count,
                last_synced_at: Some(synced_at.clone()),
            })?;
            sheets_synced += 1;

            // Replace, don't merge: remove every clean cell of this sheet first.
            self.db.delete_clean_sheet_cells(spreadsheet_id, sheet.id)?;

            let Some(values) = value_ranges.get(idx).and_then(|vr| vr.values.as_ref()) else {
                continue;
            };
            for (row_idx, row) in values.iter().enumerate() {
                for (col_idx, value) in row.iter().enumerate() {
                    let key = (sheet.id, row_idx as i32, col_idx as i32);
                    if dirty.contains(&key) {
                        continue;
                    }
                    self.db.upsert_cell(&CachedCell {
                        spreadsheet_id: spreadsheet_id.to_string(),
                        sheet_id: sheet.id,
                        row: row_idx as i32,
                        col: col_idx as i32,
                        value: Some(value.clone()),
                        formatted_value: None,
                        formula: None,
                        hyperlink: None,
                        note: None,
                        cached_at: synced_at.clone(),
                        is_dirty: false,
                    })?;
                    cells_synced += 1;
                }
            }
        }
        Ok((cells_synced, sheets_synced))
    }

    /// Push local changes to Google Sheets.
    ///
    /// All dirty cells are sent in a single `values.batchUpdate` request. Dirty
    /// flags are cleared only if that request succeeds; on failure they stay set
    /// and the error is returned, so no local edit is silently dropped.
    pub async fn push(&self, spreadsheet_id: &str) -> Result<SyncResult> {
        let start = Instant::now();

        let dirty_cells = self.db.get_dirty_cells(spreadsheet_id)?;
        if dirty_cells.is_empty() {
            return Ok(SyncResult::success(0, 0, start.elapsed()));
        }

        let sheet_titles: HashMap<i32, String> = self
            .db
            .get_sheets(spreadsheet_id)?
            .into_iter()
            .map(|s| (s.id, s.title))
            .collect();

        let mut data = Vec::new();
        let mut skipped = 0;
        for cell in &dirty_cells {
            let Some(title) = sheet_titles.get(&cell.sheet_id) else {
                skipped += 1;
                continue;
            };
            let range = format!(
                "{}!{}{}",
                quote_sheet_title(title),
                crate::api::types::CellRef::index_to_column(cell.col as u32),
                cell.row + 1
            );
            let value = cell
                .value
                .clone()
                .unwrap_or(serde_json::Value::String(String::new()));
            data.push(google_sheets4::api::ValueRange {
                range: Some(range),
                values: Some(vec![vec![value]]),
                ..Default::default()
            });
        }

        let cells_synced = data.len();
        if !data.is_empty() {
            self.client
                .batch_update_values(spreadsheet_id, data)
                .await?;
        }
        self.db.clear_dirty_flags_for_known_sheets(spreadsheet_id)?;

        let mut result = SyncResult::success(cells_synced, 0, start.elapsed());
        if skipped > 0 {
            result.status = SyncStatus::Partial;
            result.error = Some(format!(
                "{} dirty cell(s) belong to sheets missing from the cache and were not pushed",
                skipped
            ));
        }
        Ok(result)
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

/// Quote a sheet title for use in an A1 range (`'It''s'`).
pub fn quote_sheet_title(title: &str) -> String {
    format!("'{}'", title.replace('\'', "''"))
}

/// Invalidate cached data for a spreadsheet after a write went to the API.
///
/// Called by the API client after every successful write so the local cache
/// never silently holds pre-write data. Does nothing if the cache database has
/// not been created yet. Failures are reported on stderr (never ignored
/// silently) but do not fail the write that already succeeded.
pub fn invalidate_after_write(config: &crate::config::CacheConfig, spreadsheet_id: &str) {
    if !config.enabled {
        return;
    }
    let Ok(path) = config.db_path() else { return };
    if !path.exists() {
        return;
    }
    let result = CacheDb::open(config).and_then(|db| {
        if db.spreadsheet_exists(spreadsheet_id)? {
            db.invalidate_spreadsheet(spreadsheet_id)
        } else {
            Ok(())
        }
    });
    if let Err(e) = result {
        tracing::warn!(
            "write succeeded but the local cache for {} could not be invalidated ({}); run `gsheet cache invalidate {}`",
            spreadsheet_id,
            e,
            spreadsheet_id
        );
    }
}

/// Check if cache needs refresh based on TTL
///
/// A missing timestamp (never synced, or invalidated by a write) is always
/// stale. `ttl_seconds = 0` disables time-based expiry.
pub fn needs_refresh(last_synced: Option<&str>, ttl_seconds: u64) -> bool {
    if ttl_seconds == 0 {
        return last_synced.is_none();
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn sheet_titles_are_quoted_for_a1_ranges() {
        for (title, expected) in [
            ("Sheet1", "'Sheet1'"),
            ("O'Brien", "'O''Brien'"),
            ("Totals!", "'Totals!'"),
        ] {
            assert_eq!(quote_sheet_title(title), expected);
        }
    }

    #[test]
    fn freshness_distinguishes_missing_invalid_and_expired_timestamps() {
        let now = Utc::now();
        let fresh = now.to_rfc3339();
        let expired = (now - Duration::days(1)).to_rfc3339();
        for (timestamp, ttl, stale) in [
            (None, 300, true),
            (Some("not a timestamp"), 300, true),
            (Some(fresh.as_str()), 300, false),
            (Some(expired.as_str()), 300, true),
            (Some(expired.as_str()), 0, false),
            (None, 0, true),
        ] {
            assert_eq!(
                needs_refresh(timestamp, ttl),
                stale,
                "{timestamp:?}, TTL {ttl}"
            );
        }
    }
}
