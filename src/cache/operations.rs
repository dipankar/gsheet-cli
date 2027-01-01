//! Cache CRUD operations

use crate::error::{CacheError, Result};
use duckdb::params;

use super::db::CacheDb;
use super::schema::{CachedCell, CachedSheet, CachedSpreadsheet};

#[allow(dead_code)]
impl CacheDb {
    // ==================
    // Spreadsheet Operations
    // ==================

    /// Store or update spreadsheet metadata
    pub fn upsert_spreadsheet(&self, spreadsheet: &CachedSpreadsheet) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        conn.execute(
            r#"
            INSERT INTO spreadsheets (id, title, locale, time_zone, last_synced_at, etag)
            VALUES (?, ?, ?, ?, ?, ?)
            ON CONFLICT (id) DO UPDATE SET
                title = EXCLUDED.title,
                locale = EXCLUDED.locale,
                time_zone = EXCLUDED.time_zone,
                last_synced_at = EXCLUDED.last_synced_at,
                etag = EXCLUDED.etag
            "#,
            params![
                spreadsheet.id,
                spreadsheet.title,
                spreadsheet.locale,
                spreadsheet.time_zone,
                spreadsheet.last_synced_at,
                spreadsheet.etag
            ],
        )?;

        Ok(())
    }

    /// Get spreadsheet metadata
    pub fn get_spreadsheet(&self, spreadsheet_id: &str) -> Result<Option<CachedSpreadsheet>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let result = conn.query_row(
            "SELECT id, title, locale, time_zone, strftime(last_synced_at, '%Y-%m-%dT%H:%M:%SZ'), etag FROM spreadsheets WHERE id = ?",
            [spreadsheet_id],
            |row| {
                Ok(CachedSpreadsheet {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    locale: row.get(2)?,
                    time_zone: row.get(3)?,
                    last_synced_at: row.get(4)?,
                    etag: row.get(5)?,
                })
            },
        );

        match result {
            Ok(spreadsheet) => Ok(Some(spreadsheet)),
            Err(duckdb::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// List all cached spreadsheets
    pub fn list_spreadsheets(&self) -> Result<Vec<CachedSpreadsheet>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let mut stmt = conn.prepare(
            "SELECT id, title, locale, time_zone, strftime(last_synced_at, '%Y-%m-%dT%H:%M:%SZ'), etag FROM spreadsheets ORDER BY title"
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(CachedSpreadsheet {
                id: row.get(0)?,
                title: row.get(1)?,
                locale: row.get(2)?,
                time_zone: row.get(3)?,
                last_synced_at: row.get(4)?,
                etag: row.get(5)?,
            })
        })?;

        let mut spreadsheets = Vec::new();
        for row in rows {
            spreadsheets.push(row?);
        }

        Ok(spreadsheets)
    }

    /// Delete a spreadsheet and all its data
    pub fn delete_spreadsheet(&self, spreadsheet_id: &str) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        conn.execute(
            "DELETE FROM cells WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        conn.execute(
            "DELETE FROM cell_formats WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        conn.execute(
            "DELETE FROM sheets WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        conn.execute("DELETE FROM spreadsheets WHERE id = ?", [spreadsheet_id])?;

        Ok(())
    }

    // ==================
    // Sheet Operations
    // ==================

    /// Store or update sheet metadata
    pub fn upsert_sheet(&self, sheet: &CachedSheet) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        conn.execute(
            r#"
            INSERT INTO sheets (spreadsheet_id, id, title, index_, sheet_type, row_count, column_count, frozen_row_count, frozen_column_count, last_synced_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (spreadsheet_id, id) DO UPDATE SET
                title = EXCLUDED.title,
                index_ = EXCLUDED.index_,
                sheet_type = EXCLUDED.sheet_type,
                row_count = EXCLUDED.row_count,
                column_count = EXCLUDED.column_count,
                frozen_row_count = EXCLUDED.frozen_row_count,
                frozen_column_count = EXCLUDED.frozen_column_count,
                last_synced_at = EXCLUDED.last_synced_at
            "#,
            params![
                sheet.spreadsheet_id,
                sheet.id,
                sheet.title,
                sheet.index,
                sheet.sheet_type,
                sheet.row_count,
                sheet.column_count,
                sheet.frozen_row_count,
                sheet.frozen_column_count,
                sheet.last_synced_at
            ],
        )?;

        Ok(())
    }

    /// Get sheets for a spreadsheet
    pub fn get_sheets(&self, spreadsheet_id: &str) -> Result<Vec<CachedSheet>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let mut stmt = conn.prepare(
            "SELECT spreadsheet_id, id, title, index_, sheet_type, row_count, column_count, frozen_row_count, frozen_column_count, strftime(last_synced_at, '%Y-%m-%dT%H:%M:%SZ') FROM sheets WHERE spreadsheet_id = ? ORDER BY index_"
        )?;

        let rows = stmt.query_map([spreadsheet_id], |row| {
            Ok(CachedSheet {
                spreadsheet_id: row.get(0)?,
                id: row.get(1)?,
                title: row.get(2)?,
                index: row.get(3)?,
                sheet_type: row.get(4)?,
                row_count: row.get(5)?,
                column_count: row.get(6)?,
                frozen_row_count: row.get(7)?,
                frozen_column_count: row.get(8)?,
                last_synced_at: row.get(9)?,
            })
        })?;

        let mut sheets = Vec::new();
        for row in rows {
            sheets.push(row?);
        }

        Ok(sheets)
    }

    // ==================
    // Cell Operations
    // ==================

    /// Store or update a cell
    pub fn upsert_cell(&self, cell: &CachedCell) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let value_json = cell.value.as_ref().map(|v| v.to_string());

        conn.execute(
            r#"
            INSERT INTO cells (spreadsheet_id, sheet_id, row, col, value, formatted_value, formula, hyperlink, note, cached_at, is_dirty)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (spreadsheet_id, sheet_id, row, col) DO UPDATE SET
                value = EXCLUDED.value,
                formatted_value = EXCLUDED.formatted_value,
                formula = EXCLUDED.formula,
                hyperlink = EXCLUDED.hyperlink,
                note = EXCLUDED.note,
                cached_at = EXCLUDED.cached_at,
                is_dirty = EXCLUDED.is_dirty
            "#,
            params![
                cell.spreadsheet_id,
                cell.sheet_id,
                cell.row,
                cell.col,
                value_json,
                cell.formatted_value,
                cell.formula,
                cell.hyperlink,
                cell.note,
                cell.cached_at,
                cell.is_dirty
            ],
        )?;

        Ok(())
    }

    /// Get a cell
    pub fn get_cell(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        row: i32,
        col: i32,
    ) -> Result<Option<CachedCell>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let result = conn.query_row(
            "SELECT spreadsheet_id, sheet_id, row, col, value, formatted_value, formula, hyperlink, note, strftime(cached_at, '%Y-%m-%dT%H:%M:%SZ'), is_dirty FROM cells WHERE spreadsheet_id = ? AND sheet_id = ? AND row = ? AND col = ?",
            params![spreadsheet_id, sheet_id, row, col],
            |row| {
                let value_str: Option<String> = row.get(4)?;
                let value = value_str.and_then(|s| serde_json::from_str(&s).ok());

                Ok(CachedCell {
                    spreadsheet_id: row.get(0)?,
                    sheet_id: row.get(1)?,
                    row: row.get(2)?,
                    col: row.get(3)?,
                    value,
                    formatted_value: row.get(5)?,
                    formula: row.get(6)?,
                    hyperlink: row.get(7)?,
                    note: row.get(8)?,
                    cached_at: row.get(9)?,
                    is_dirty: row.get(10)?,
                })
            },
        );

        match result {
            Ok(cell) => Ok(Some(cell)),
            Err(duckdb::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get all dirty cells for a spreadsheet
    pub fn get_dirty_cells(&self, spreadsheet_id: &str) -> Result<Vec<CachedCell>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

        let mut stmt = conn.prepare(
            "SELECT spreadsheet_id, sheet_id, row, col, value, formatted_value, formula, hyperlink, note, strftime(cached_at, '%Y-%m-%dT%H:%M:%SZ'), is_dirty FROM cells WHERE spreadsheet_id = ? AND is_dirty = true ORDER BY sheet_id, row, col"
        )?;

        let rows = stmt.query_map([spreadsheet_id], |row| {
            let value_str: Option<String> = row.get(4)?;
            let value = value_str.and_then(|s| serde_json::from_str(&s).ok());

            Ok(CachedCell {
                spreadsheet_id: row.get(0)?,
                sheet_id: row.get(1)?,
                row: row.get(2)?,
                col: row.get(3)?,
                value,
                formatted_value: row.get(5)?,
                formula: row.get(6)?,
                hyperlink: row.get(7)?,
                note: row.get(8)?,
                cached_at: row.get(9)?,
                is_dirty: row.get(10)?,
            })
        })?;

        let mut cells = Vec::new();
        for row in rows {
            cells.push(row?);
        }

        Ok(cells)
    }

    /// Clear dirty flags for all cells in a spreadsheet
    pub fn clear_dirty_flags(&self, spreadsheet_id: &str) -> Result<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(
            "UPDATE cells SET is_dirty = false WHERE spreadsheet_id = ? AND is_dirty = true",
            [spreadsheet_id],
        )?;
        Ok(rows)
    }

    /// Delete all cells for a spreadsheet
    pub fn delete_cells(&self, spreadsheet_id: &str) -> Result<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(
            "DELETE FROM cells WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        Ok(rows)
    }

    /// Delete cells for a specific sheet
    pub fn delete_sheet_cells(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(
            "DELETE FROM cells WHERE spreadsheet_id = ? AND sheet_id = ?",
            params![spreadsheet_id, sheet_id],
        )?;
        Ok(rows)
    }

    /// Delete the non-dirty cells of one sheet.
    pub fn delete_clean_sheet_cells(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(
            "DELETE FROM cells WHERE spreadsheet_id = ? AND sheet_id = ? AND is_dirty = false",
            params![spreadsheet_id, sheet_id],
        )?;
        Ok(rows)
    }

    /// Delete one sheet's metadata row (cells are handled separately).
    pub fn delete_sheet_row(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let dirty: i64 = conn.query_row(
            "SELECT COUNT(*) FROM cells WHERE spreadsheet_id = ? AND sheet_id = ? AND is_dirty = true",
            params![spreadsheet_id, sheet_id],
            |row| row.get(0),
        )?;
        if dirty == 0 {
            conn.execute(
                "DELETE FROM sheets WHERE spreadsheet_id = ? AND id = ?",
                params![spreadsheet_id, sheet_id],
            )?;
        }
        Ok(())
    }

    /// Clear dirty flags only for cells whose sheet is known (i.e. was pushed).
    pub fn clear_dirty_flags_for_known_sheets(&self, spreadsheet_id: &str) -> Result<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(
            "UPDATE cells SET is_dirty = false WHERE spreadsheet_id = ? AND is_dirty = true \
             AND sheet_id IN (SELECT id FROM sheets WHERE spreadsheet_id = ?)",
            params![spreadsheet_id, spreadsheet_id],
        )?;
        Ok(rows)
    }

    /// Drop cached values for a spreadsheet after a remote write and mark it
    /// as never synced. Dirty (unpushed) cells are kept.
    pub fn invalidate_spreadsheet(&self, spreadsheet_id: &str) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        conn.execute(
            "DELETE FROM cells WHERE spreadsheet_id = ? AND is_dirty = false",
            [spreadsheet_id],
        )?;
        conn.execute(
            "DELETE FROM cell_formats WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        conn.execute(
            "UPDATE spreadsheets SET last_synced_at = NULL WHERE id = ?",
            [spreadsheet_id],
        )?;
        conn.execute(
            "UPDATE sheets SET last_synced_at = NULL WHERE spreadsheet_id = ?",
            [spreadsheet_id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::sync::needs_refresh;
    use serde_json::json;

    const SYNCED: &str = "2026-01-15T10:00:00Z";

    fn spreadsheet() -> CachedSpreadsheet {
        CachedSpreadsheet {
            id: "book".into(),
            title: "Budget".into(),
            locale: Some("en_US".into()),
            time_zone: Some("UTC".into()),
            last_synced_at: Some(SYNCED.into()),
            etag: Some("v1".into()),
        }
    }

    fn sheet() -> CachedSheet {
        CachedSheet {
            spreadsheet_id: "book".into(),
            id: 7,
            title: "January".into(),
            index: 0,
            sheet_type: "GRID".into(),
            row_count: Some(50),
            column_count: Some(10),
            frozen_row_count: 1,
            frozen_column_count: 0,
            last_synced_at: Some(SYNCED.into()),
        }
    }

    fn cell(row: i32, is_dirty: bool) -> CachedCell {
        CachedCell {
            spreadsheet_id: "book".into(),
            sheet_id: 7,
            row,
            col: 2,
            value: Some(json!(42)),
            formatted_value: Some("42.00".into()),
            formula: Some("=6*7".into()),
            hyperlink: None,
            note: None,
            cached_at: SYNCED.into(),
            is_dirty,
        }
    }

    #[test]
    fn upserts_replace_metadata_and_values_at_the_same_keys() -> Result<()> {
        let db = CacheDb::open_in_memory()?;
        let mut book = spreadsheet();
        let mut tab = sheet();
        let mut entry = cell(3, false);
        db.upsert_spreadsheet(&book)?;
        db.upsert_sheet(&tab)?;
        db.upsert_cell(&entry)?;

        let saved = db.get_spreadsheet("book")?.unwrap();
        assert_eq!(saved.title, book.title);
        assert_eq!(saved.last_synced_at, book.last_synced_at);
        let sheets = db.get_sheets("book")?;
        assert_eq!(sheets[0].title, tab.title);
        assert_eq!(sheets[0].frozen_row_count, 1);
        let saved = db.get_cell("book", 7, 3, 2)?.unwrap();
        assert_eq!(saved.value, entry.value);
        assert_eq!(saved.formula, entry.formula);
        assert_eq!(saved.formatted_value, entry.formatted_value);
        assert!(!saved.is_dirty);

        book.title = "Revised budget".into();
        tab.title = "February".into();
        entry.value = Some(json!("pending"));
        entry.formula = None;
        entry.formatted_value = None;
        entry.is_dirty = true;
        db.upsert_spreadsheet(&book)?;
        db.upsert_sheet(&tab)?;
        db.upsert_cell(&entry)?;

        let stats = db.get_stats()?;
        assert_eq!(stats.spreadsheet_count, 1);
        assert_eq!(stats.sheet_count, 1);
        assert_eq!(stats.cell_count, 1);
        assert_eq!(db.get_spreadsheet("book")?.unwrap().title, book.title);
        assert_eq!(db.get_sheets("book")?[0].title, tab.title);
        let saved = db.get_cell("book", 7, 3, 2)?.unwrap();
        assert_eq!(saved.value, entry.value);
        assert_eq!(saved.formula, None);
        assert_eq!(saved.formatted_value, None);
        assert!(saved.is_dirty);
        Ok(())
    }

    #[test]
    fn deleting_clean_cells_preserves_edits_and_other_sheets() -> Result<()> {
        let db = CacheDb::open_in_memory()?;
        db.upsert_cell(&cell(1, false))?;
        db.upsert_cell(&cell(2, true))?;
        db.upsert_cell(&CachedCell {
            sheet_id: 8,
            ..cell(1, false)
        })?;
        db.upsert_cell(&CachedCell {
            spreadsheet_id: "other".into(),
            ..cell(2, true)
        })?;

        assert_eq!(db.delete_clean_sheet_cells("book", 7)?, 1);
        assert!(db.get_cell("book", 7, 1, 2)?.is_none());
        assert!(db.get_cell("book", 8, 1, 2)?.is_some());
        let dirty = db.get_dirty_cells("book")?;
        assert_eq!(dirty.len(), 1);
        assert_eq!(dirty[0].row, 2);
        assert_eq!(db.clear_dirty_flags("book")?, 1);
        assert!(db.get_dirty_cells("book")?.is_empty());
        assert!(!db.get_cell("book", 7, 2, 2)?.unwrap().is_dirty);
        assert_eq!(db.get_dirty_cells("other")?.len(), 1);
        Ok(())
    }

    #[test]
    fn clearing_pushed_edits_skips_cells_on_unknown_sheets() -> Result<()> {
        let db = CacheDb::open_in_memory()?;
        db.upsert_sheet(&sheet())?;
        db.upsert_cell(&cell(1, true))?;
        db.upsert_cell(&CachedCell {
            sheet_id: 8,
            ..cell(1, true)
        })?;
        assert_eq!(db.clear_dirty_flags_for_known_sheets("book")?, 1);
        let pending = db.get_dirty_cells("book")?;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].sheet_id, 8);
        Ok(())
    }

    #[test]
    fn invalidation_marks_metadata_stale_and_keeps_pending_edits() -> Result<()> {
        let db = CacheDb::open_in_memory()?;
        db.upsert_spreadsheet(&spreadsheet())?;
        db.upsert_sheet(&sheet())?;
        db.upsert_cell(&cell(1, false))?;
        db.upsert_cell(&cell(2, true))?;

        // A zero TTL rules out ordinary time-based expiry.
        let before = db.get_spreadsheet("book")?.unwrap();
        assert!(!needs_refresh(before.last_synced_at.as_deref(), 0));
        db.invalidate_spreadsheet("book")?;
        let after = db.get_spreadsheet("book")?.unwrap();
        assert!(needs_refresh(after.last_synced_at.as_deref(), 0));
        assert_eq!(db.get_sheets("book")?[0].last_synced_at, None);
        assert!(db.get_cell("book", 7, 1, 2)?.is_none());
        assert!(db.get_cell("book", 7, 2, 2)?.unwrap().is_dirty);
        Ok(())
    }
}
