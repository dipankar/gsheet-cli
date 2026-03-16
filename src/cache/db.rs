//! DuckDB connection management

use crate::config::CacheConfig;
use crate::error::{CacheError, Result};
use duckdb::{Connection, params};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// DuckDB cache database manager
pub struct CacheDb {
    pub(crate) conn: Arc<Mutex<Connection>>,
}

impl CacheDb {
    /// Open or create the cache database
    pub fn open(config: &CacheConfig) -> Result<Self> {
        let db_path = config.db_path()?;

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Initialize schema
        db.init_schema()?;

        Ok(db)
    }

    /// Open an in-memory database (for testing)
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        db.init_schema()?;

        Ok(db)
    }

    /// Get a reference to the connection
    pub fn connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.conn)
    }

    /// Execute a query that doesn't return results
    pub fn execute(&self, sql: &str, params: &[&dyn duckdb::ToSql]) -> Result<usize> {
        let conn = self.conn.lock().map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(sql, params)?;
        Ok(rows)
    }

    /// Execute a query and return results
    pub fn query<T, F>(&self, sql: &str, params: &[&dyn duckdb::ToSql], mut mapper: F) -> Result<Vec<T>>
    where
        F: FnMut(&duckdb::Row<'_>) -> Result<T>,
    {
        let conn = self.conn.lock().map_err(|e| CacheError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, |row| {
            mapper(row).map_err(|e| duckdb::Error::InvalidParameterName(e.to_string()))
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row.map_err(|e| CacheError::Database(e.to_string()))?);
        }

        Ok(results)
    }

    /// Begin a transaction
    pub fn begin_transaction(&self) -> Result<()> {
        self.execute("BEGIN TRANSACTION", &[])?;
        Ok(())
    }

    /// Commit a transaction
    pub fn commit(&self) -> Result<()> {
        self.execute("COMMIT", &[])?;
        Ok(())
    }

    /// Rollback a transaction
    pub fn rollback(&self) -> Result<()> {
        self.execute("ROLLBACK", &[])?;
        Ok(())
    }

    /// Get database statistics
    pub fn get_stats(&self) -> Result<CacheStats> {
        let conn = self.conn.lock().map_err(|e| CacheError::Database(e.to_string()))?;

        let spreadsheet_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM spreadsheets", [], |row| row.get(0))
            .unwrap_or(0);

        let sheet_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM sheets", [], |row| row.get(0))
            .unwrap_or(0);

        let cell_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM cells", [], |row| row.get(0))
            .unwrap_or(0);

        let dirty_cell_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM cells WHERE is_dirty = true", [], |row| row.get(0))
            .unwrap_or(0);

        Ok(CacheStats {
            spreadsheet_count: spreadsheet_count as usize,
            sheet_count: sheet_count as usize,
            cell_count: cell_count as usize,
            dirty_cell_count: dirty_cell_count as usize,
        })
    }

    /// Clear all cached data
    pub fn clear_all(&self) -> Result<()> {
        self.execute("DELETE FROM cells", &[])?;
        self.execute("DELETE FROM cell_formats", &[])?;
        self.execute("DELETE FROM sheets", &[])?;
        self.execute("DELETE FROM spreadsheets", &[])?;
        self.execute("DELETE FROM sync_history", &[])?;
        Ok(())
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub spreadsheet_count: usize,
    pub sheet_count: usize,
    pub cell_count: usize,
    pub dirty_cell_count: usize,
}

impl std::fmt::Display for CacheStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Cache Statistics:")?;
        writeln!(f, "  Spreadsheets: {}", self.spreadsheet_count)?;
        writeln!(f, "  Sheets: {}", self.sheet_count)?;
        writeln!(f, "  Cells: {}", self.cell_count)?;
        writeln!(f, "  Dirty cells: {}", self.dirty_cell_count)
    }
}
