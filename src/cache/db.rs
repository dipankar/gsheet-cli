//! DuckDB connection management

use crate::config::CacheConfig;
use crate::error::{CacheError, Result};
use duckdb::Connection;
use std::sync::{Arc, Mutex};
use tracing::info;

/// DuckDB cache database manager
pub struct CacheDb {
    pub(crate) conn: Arc<Mutex<Connection>>,
}

#[allow(dead_code)]
impl CacheDb {
    /// Open or create the cache database
    pub fn open(config: &CacheConfig) -> Result<Self> {
        let db_path = config.db_path()?;
        info!(path = ?db_path, "Opening cache database");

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
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
        let rows = conn.execute(sql, params)?;
        Ok(rows)
    }

    /// Execute a query and return results
    pub fn query<T, F>(
        &self,
        sql: &str,
        params: &[&dyn duckdb::ToSql],
        mut mapper: F,
    ) -> Result<Vec<T>>
    where
        F: FnMut(&duckdb::Row<'_>) -> Result<T>,
    {
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;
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
        let conn = self
            .conn
            .lock()
            .map_err(|e| CacheError::Database(e.to_string()))?;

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
            .query_row(
                "SELECT COUNT(*) FROM cells WHERE is_dirty = true",
                [],
                |row| row.get(0),
            )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let db = CacheDb::open_in_memory().unwrap();
        let stats = db.get_stats().unwrap();
        assert_eq!(stats.spreadsheet_count, 0);
        assert_eq!(stats.sheet_count, 0);
        assert_eq!(stats.cell_count, 0);
        assert_eq!(stats.dirty_cell_count, 0);
    }

    #[test]
    fn test_execute_simple_query() {
        let db = CacheDb::open_in_memory().unwrap();
        // The schema is already initialized, test a simple insert
        let result = db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"test_id" as &dyn duckdb::ToSql, &"Test Spreadsheet"],
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_stats_after_insert() {
        let db = CacheDb::open_in_memory().unwrap();

        // Insert a spreadsheet
        db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"test_id" as &dyn duckdb::ToSql, &"Test Spreadsheet"],
        )
        .unwrap();

        let stats = db.get_stats().unwrap();
        assert_eq!(stats.spreadsheet_count, 1);
    }

    #[test]
    fn test_clear_all() {
        let db = CacheDb::open_in_memory().unwrap();

        // Insert a spreadsheet
        db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"test_id" as &dyn duckdb::ToSql, &"Test Spreadsheet"],
        )
        .unwrap();

        // Verify it was inserted
        let stats = db.get_stats().unwrap();
        assert_eq!(stats.spreadsheet_count, 1);

        // Clear all
        db.clear_all().unwrap();

        // Verify it was cleared
        let stats = db.get_stats().unwrap();
        assert_eq!(stats.spreadsheet_count, 0);
    }

    #[test]
    fn test_connection_returns_arc() {
        let db = CacheDb::open_in_memory().unwrap();
        let conn = db.connection();
        assert!(Arc::strong_count(&conn) >= 1);
    }

    #[test]
    fn test_cache_stats_display() {
        let stats = CacheStats {
            spreadsheet_count: 1,
            sheet_count: 2,
            cell_count: 100,
            dirty_cell_count: 5,
        };
        let display = format!("{}", stats);
        assert!(display.contains("Spreadsheets: 1"));
        assert!(display.contains("Sheets: 2"));
        assert!(display.contains("Cells: 100"));
        assert!(display.contains("Dirty cells: 5"));
    }

    #[test]
    fn test_transaction() {
        let db = CacheDb::open_in_memory().unwrap();

        // Begin transaction
        db.begin_transaction().unwrap();

        // Insert within transaction
        db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"txn_test" as &dyn duckdb::ToSql, &"Transaction Test"],
        )
        .unwrap();

        // Commit
        db.commit().unwrap();

        // Verify committed
        let stats = db.get_stats().unwrap();
        assert_eq!(stats.spreadsheet_count, 1);
    }

    #[test]
    fn test_query_with_mapper() {
        let db = CacheDb::open_in_memory().unwrap();

        // Insert test data
        db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"id1" as &dyn duckdb::ToSql, &"Sheet 1"],
        )
        .unwrap();
        db.execute(
            "INSERT INTO spreadsheets (id, title) VALUES (?, ?)",
            &[&"id2" as &dyn duckdb::ToSql, &"Sheet 2"],
        )
        .unwrap();

        // Query with mapper
        let results: Vec<String> = db
            .query("SELECT id FROM spreadsheets ORDER BY id", &[], |row| {
                Ok(row.get::<_, String>(0)?)
            })
            .unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0], "id1");
        assert_eq!(results[1], "id2");
    }
}
