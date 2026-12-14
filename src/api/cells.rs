//! Cell and range operations

use crate::error::Result;

use super::client::SheetsClient;

impl SheetsClient {
    /// Get a single cell value
    pub async fn get_cell(
        &self,
        spreadsheet_id: &str,
        cell: &str,
    ) -> Result<Option<serde_json::Value>> {
        let range = self.get_values(spreadsheet_id, cell).await?;

        Ok(range
            .values
            .and_then(|rows| rows.into_iter().next())
            .and_then(|row| row.into_iter().next()))
    }

    /// Set a single cell value
    pub async fn set_cell(
        &self,
        spreadsheet_id: &str,
        cell: &str,
        value: serde_json::Value,
    ) -> Result<()> {
        self.update_values(spreadsheet_id, cell, vec![vec![value]])
            .await?;
        Ok(())
    }

    /// Get values as a 2D vector of strings (convenient for display)
    #[allow(dead_code)]
    pub async fn get_values_as_strings(
        &self,
        spreadsheet_id: &str,
        range: &str,
    ) -> Result<Vec<Vec<String>>> {
        let value_range = self.get_values(spreadsheet_id, range).await?;

        let values = value_range.values.unwrap_or_default();

        Ok(values
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|v| match v {
                        serde_json::Value::String(s) => s,
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        serde_json::Value::Null => String::new(),
                        other => other.to_string(),
                    })
                    .collect()
            })
            .collect())
    }

    /// Find cells matching a pattern
    pub async fn find_cells(
        &self,
        spreadsheet_id: &str,
        range: &str,
        pattern: &str,
    ) -> Result<Vec<CellMatch>> {
        // Validate the pattern before spending an API call.
        let regex = regex::Regex::new(pattern)?;
        let values = self.get_values(spreadsheet_id, range).await?;

        // Values are relative to the top-left of the returned range, so offset
        // them to report absolute cell references (e.g. a match in the first
        // cell of "B5:D10" is B5, not A1).
        let (row_off, col_off) = values
            .range
            .as_deref()
            .and_then(super::types::Range::parse)
            .map(|r| {
                (
                    r.start.row_index() as usize,
                    r.start.column_index() as usize,
                )
            })
            .unwrap_or((0, 0));

        let mut matches = Vec::new();

        if let Some(rows) = values.values {
            for (row_idx, row) in rows.iter().enumerate() {
                for (col_idx, cell) in row.iter().enumerate() {
                    let cell_str = match cell {
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };

                    if regex.is_match(&cell_str) {
                        let col = col_off + col_idx;
                        matches.push(CellMatch {
                            row: row_off + row_idx + 1,
                            col: col + 1,
                            col_letter: super::types::CellRef::index_to_column(col as u32),
                            value: cell_str,
                        });
                    }
                }
            }
        }

        Ok(matches)
    }
}

/// A cell that matched a search pattern
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CellMatch {
    pub row: usize,
    pub col: usize,
    pub col_letter: String,
    pub value: String,
}

impl CellMatch {
    /// Get cell reference string (e.g., "A1")
    pub fn cell_ref(&self) -> String {
        format!("{}{}", self.col_letter, self.row)
    }
}

/// Helper to parse CSV data into values for update
pub fn parse_csv_to_values(csv_data: &str) -> Result<Vec<Vec<serde_json::Value>>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(csv_data.as_bytes());

    let mut values = Vec::new();

    for result in reader.records() {
        let record = result?;
        let row: Vec<serde_json::Value> = record
            .iter()
            .map(|s| {
                // Try to parse as number, otherwise keep as string
                if let Ok(n) = s.parse::<f64>() {
                    serde_json::Value::Number(
                        serde_json::Number::from_f64(n)
                            .unwrap_or_else(|| serde_json::Number::from(0)),
                    )
                } else if let Ok(b) = s.parse::<bool>() {
                    serde_json::Value::Bool(b)
                } else {
                    serde_json::Value::String(s.to_string())
                }
            })
            .collect();
        values.push(row);
    }

    Ok(values)
}

/// Helper to convert values to CSV string
#[allow(dead_code)]
pub fn values_to_csv(values: &[Vec<serde_json::Value>]) -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());

    for row in values {
        let record: Vec<String> = row
            .iter()
            .map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Bool(b) => b.to_string(),
                serde_json::Value::Null => String::new(),
                other => other.to_string(),
            })
            .collect();

        let _ = writer.write_record(&record);
    }

    String::from_utf8(writer.into_inner().unwrap_or_default()).unwrap_or_default()
}

// Implement From<csv::Error> for our Error type
impl From<csv::Error> for crate::error::Error {
    fn from(err: csv::Error) -> Self {
        crate::error::Error::Usage(format!("CSV error: {}", err))
    }
}

impl From<regex::Error> for crate::error::Error {
    fn from(err: regex::Error) -> Self {
        crate::error::Error::Usage(format!("Regex error: {}", err))
    }
}
