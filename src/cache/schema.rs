//! DuckDB schema definitions

use super::db::CacheDb;
use crate::error::Result;

#[allow(dead_code)]
impl CacheDb {
    /// Initialize the database schema
    pub fn init_schema(&self) -> Result<()> {
        // Spreadsheet metadata
        self.execute(
            r#"
            CREATE TABLE IF NOT EXISTS spreadsheets (
                id VARCHAR PRIMARY KEY,
                title VARCHAR NOT NULL,
                locale VARCHAR,
                time_zone VARCHAR,
                last_synced_at TIMESTAMP,
                etag VARCHAR,
                metadata JSON
            )
            "#,
            &[],
        )?;

        // Sheets within spreadsheets
        self.execute(
            r#"
            CREATE TABLE IF NOT EXISTS sheets (
                spreadsheet_id VARCHAR NOT NULL,
                id INTEGER NOT NULL,
                title VARCHAR NOT NULL,
                index_ INTEGER NOT NULL,
                sheet_type VARCHAR DEFAULT 'GRID',
                row_count INTEGER,
                column_count INTEGER,
                frozen_row_count INTEGER DEFAULT 0,
                frozen_column_count INTEGER DEFAULT 0,
                last_synced_at TIMESTAMP,
                PRIMARY KEY (spreadsheet_id, id)
            )
            "#,
            &[],
        )?;

        // Cell data cache
        self.execute(
            r#"
            CREATE TABLE IF NOT EXISTS cells (
                spreadsheet_id VARCHAR NOT NULL,
                sheet_id INTEGER NOT NULL,
                row INTEGER NOT NULL,
                col INTEGER NOT NULL,
                value JSON,
                formatted_value VARCHAR,
                formula VARCHAR,
                hyperlink VARCHAR,
                note VARCHAR,
                cached_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                is_dirty BOOLEAN DEFAULT FALSE,
                PRIMARY KEY (spreadsheet_id, sheet_id, row, col)
            )
            "#,
            &[],
        )?;

        // Cell formatting cache
        self.execute(
            r#"
            CREATE TABLE IF NOT EXISTS cell_formats (
                spreadsheet_id VARCHAR NOT NULL,
                sheet_id INTEGER NOT NULL,
                row INTEGER NOT NULL,
                col INTEGER NOT NULL,
                format JSON,
                PRIMARY KEY (spreadsheet_id, sheet_id, row, col)
            )
            "#,
            &[],
        )?;

        // Sync history
        self.execute(
            r#"
            CREATE TABLE IF NOT EXISTS sync_history (
                id INTEGER PRIMARY KEY,
                spreadsheet_id VARCHAR NOT NULL,
                sync_type VARCHAR NOT NULL,
                started_at TIMESTAMP NOT NULL,
                completed_at TIMESTAMP,
                status VARCHAR NOT NULL,
                cells_synced INTEGER,
                error_message VARCHAR
            )
            "#,
            &[],
        )?;

        // Create sequence for sync_history if it doesn't exist
        self.execute(
            r#"
            CREATE SEQUENCE IF NOT EXISTS sync_history_seq START 1
            "#,
            &[],
        )?;

        // Create indexes
        self.execute(
            r#"
            CREATE INDEX IF NOT EXISTS idx_cells_dirty
            ON cells(spreadsheet_id, is_dirty)
            "#,
            &[],
        )?;

        self.execute(
            r#"
            CREATE INDEX IF NOT EXISTS idx_cells_location
            ON cells(spreadsheet_id, sheet_id, row, col)
            "#,
            &[],
        )?;

        self.execute(
            r#"
            CREATE INDEX IF NOT EXISTS idx_sheets_spreadsheet
            ON sheets(spreadsheet_id)
            "#,
            &[],
        )?;

        Ok(())
    }

    /// Check if a spreadsheet exists in the cache
    pub fn spreadsheet_exists(&self, spreadsheet_id: &str) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| crate::error::CacheError::Database(e.to_string()))?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM spreadsheets WHERE id = ?",
            [spreadsheet_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// Check if a sheet exists in the cache
    pub fn sheet_exists(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| crate::error::CacheError::Database(e.to_string()))?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sheets WHERE spreadsheet_id = ? AND id = ?",
            duckdb::params![spreadsheet_id, sheet_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }
}

/// Cached spreadsheet metadata
#[derive(Debug, Clone)]
pub struct CachedSpreadsheet {
    pub id: String,
    pub title: String,
    pub locale: Option<String>,
    pub time_zone: Option<String>,
    pub last_synced_at: Option<String>, // ISO 8601 string
    pub etag: Option<String>,
}

/// Cached sheet metadata
#[derive(Debug, Clone)]
pub struct CachedSheet {
    pub spreadsheet_id: String,
    pub id: i32,
    pub title: String,
    pub index: i32,
    pub sheet_type: String,
    pub row_count: Option<i32>,
    pub column_count: Option<i32>,
    pub frozen_row_count: i32,
    pub frozen_column_count: i32,
    pub last_synced_at: Option<String>, // ISO 8601 string
}

/// Cached cell data
#[derive(Debug, Clone)]
pub struct CachedCell {
    pub spreadsheet_id: String,
    pub sheet_id: i32,
    pub row: i32,
    pub col: i32,
    pub value: Option<serde_json::Value>,
    pub formatted_value: Option<String>,
    pub formula: Option<String>,
    pub hyperlink: Option<String>,
    pub note: Option<String>,
    pub cached_at: String, // ISO 8601 string
    pub is_dirty: bool,
}
