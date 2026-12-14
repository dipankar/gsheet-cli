//! MCP tool definitions for Google Sheets operations
//!
//! This module defines the tools exposed via the MCP server.
//! Note: The actual implementation depends on the rmcp crate's API,
//! which may need to be adjusted based on the specific version used.

use crate::api::SheetsClient;
use crate::auth::AuthManager;
use crate::config::AppConfig;
use crate::error::Result;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Tool handler for Google Sheets operations
pub struct GSheetTools {
    config: AppConfig,
}

impl GSheetTools {
    pub fn new(config: AppConfig) -> Result<Self> {
        Ok(Self { config })
    }

    /// Create an authenticated client. Writes made through it invalidate the
    /// local cache, exactly like the CLI.
    async fn get_client(&self) -> Result<SheetsClient> {
        let auth = AuthManager::from_config(&self.config.auth).await?;
        Ok(SheetsClient::new(&auth)?.with_cache_invalidation(&self.config.cache))
    }
}

// Tool input/output types
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReadRangeInput {
    /// Spreadsheet ID
    pub spreadsheet_id: String,
    /// Range in A1 notation (e.g., "Sheet1!A1:D10")
    pub range: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ReadRangeOutput {
    /// The values in the range
    pub values: Vec<Vec<serde_json::Value>>,
    /// The range that was read
    pub range: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WriteRangeInput {
    /// Spreadsheet ID
    pub spreadsheet_id: String,
    /// Range in A1 notation
    pub range: String,
    /// Values to write (2D array)
    pub values: Vec<Vec<serde_json::Value>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct WriteRangeOutput {
    /// Number of cells updated
    pub updated_cells: usize,
    /// The range that was updated
    pub updated_range: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListSheetsInput {
    /// Spreadsheet ID
    pub spreadsheet_id: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SheetInfo {
    pub id: i32,
    pub title: String,
    pub row_count: i32,
    pub column_count: i32,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateSheetInput {
    /// Spreadsheet ID
    pub spreadsheet_id: String,
    /// Name for the new sheet
    pub title: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FormatRangeInput {
    /// Spreadsheet ID
    pub spreadsheet_id: String,
    /// Range in A1 notation
    pub range: String,
    /// Background color (hex, e.g., "#FF0000")
    pub background_color: Option<String>,
    /// Text color (hex)
    pub text_color: Option<String>,
    /// Bold formatting
    pub bold: Option<bool>,
    /// Italic formatting
    pub italic: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RunMacroInput {
    /// Spreadsheet/Script ID
    pub spreadsheet_id: String,
    /// Function name to execute
    pub function_name: String,
    /// Arguments to pass to the function
    pub args: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ClearRangeInput {
    pub spreadsheet_id: String,
    pub range: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AppendRowsInput {
    pub spreadsheet_id: String,
    /// Sheet name or range to append after (e.g. "Sheet1")
    pub range: String,
    pub values: Vec<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindInRangeInput {
    pub spreadsheet_id: String,
    pub range: String,
    /// Regular expression
    pub pattern: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeleteSheetInput {
    pub spreadsheet_id: String,
    pub title: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameSheetInput {
    pub spreadsheet_id: String,
    pub title: String,
    pub new_title: String,
}

// Tool implementations
impl GSheetTools {
    /// Clear values in a range (formatting is kept)
    pub async fn clear_range(&self, input: ClearRangeInput) -> Result<serde_json::Value> {
        let client = self.get_client().await?;
        let cleared = client
            .clear_values(&input.spreadsheet_id, &input.range)
            .await?;
        Ok(serde_json::json!({ "cleared_range": cleared }))
    }

    /// Append rows after the last row of data
    pub async fn append_rows(&self, input: AppendRowsInput) -> Result<serde_json::Value> {
        let client = self.get_client().await?;
        let result = client
            .append_values(&input.spreadsheet_id, &input.range, input.values)
            .await?;
        Ok(serde_json::json!({
            "updated_cells": result.updated_cells,
            "updated_rows": result.updated_rows,
            "table_range": result.table_range,
        }))
    }

    /// Find cells whose value matches a regex
    pub async fn find_in_range(&self, input: FindInRangeInput) -> Result<serde_json::Value> {
        let client = self.get_client().await?;
        let matches = client
            .find_cells(&input.spreadsheet_id, &input.range, &input.pattern)
            .await?;
        Ok(serde_json::Value::Array(
            matches
                .iter()
                .map(|m| {
                    serde_json::json!({
                        "cell": m.cell_ref(),
                        "row": m.row,
                        "column": m.col_letter,
                        "value": m.value,
                    })
                })
                .collect(),
        ))
    }

    /// Delete a sheet by title
    pub async fn delete_sheet(&self, input: DeleteSheetInput) -> Result<serde_json::Value> {
        let client = self.get_client().await?;
        client
            .delete_sheet_by_name(&input.spreadsheet_id, &input.title)
            .await?;
        Ok(serde_json::json!({ "deleted": input.title }))
    }

    /// Rename a sheet
    pub async fn rename_sheet(&self, input: RenameSheetInput) -> Result<serde_json::Value> {
        let client = self.get_client().await?;
        client
            .rename_sheet_by_name(&input.spreadsheet_id, &input.title, &input.new_title)
            .await?;
        Ok(serde_json::json!({ "renamed": input.title, "title": input.new_title }))
    }

    /// Read values from a range
    pub async fn read_range(&self, input: ReadRangeInput) -> Result<ReadRangeOutput> {
        let client = self.get_client().await?;
        let values = client
            .get_values(&input.spreadsheet_id, &input.range)
            .await?;

        Ok(ReadRangeOutput {
            values: values.values.unwrap_or_default(),
            range: values.range.unwrap_or(input.range),
        })
    }

    /// Write values to a range
    pub async fn write_range(&self, input: WriteRangeInput) -> Result<WriteRangeOutput> {
        let client = self.get_client().await?;
        let result = client
            .update_values(&input.spreadsheet_id, &input.range, input.values)
            .await?;

        Ok(WriteRangeOutput {
            updated_cells: result.updated_cells,
            updated_range: result.updated_range.unwrap_or(input.range),
        })
    }

    /// List all sheets in a spreadsheet
    pub async fn list_sheets(&self, input: ListSheetsInput) -> Result<Vec<SheetInfo>> {
        let client = self.get_client().await?;
        let sheets = client.list_sheets(&input.spreadsheet_id).await?;

        Ok(sheets
            .into_iter()
            .map(|s| SheetInfo {
                id: s.id,
                title: s.title,
                row_count: s.row_count,
                column_count: s.column_count,
            })
            .collect())
    }

    /// Create a new sheet
    pub async fn create_sheet(&self, input: CreateSheetInput) -> Result<SheetInfo> {
        let client = self.get_client().await?;
        let sheet = client
            .create_sheet(&input.spreadsheet_id, &input.title, None)
            .await?;

        Ok(SheetInfo {
            id: sheet.id,
            title: sheet.title,
            row_count: sheet.row_count,
            column_count: sheet.column_count,
        })
    }

    /// Format a range
    pub async fn format_range(&self, input: FormatRangeInput) -> Result<String> {
        let client = self.get_client().await?;

        let mut format = crate::api::formatting::CellFormatOptions::default();

        if let Some(bg) = input.background_color {
            format.background_color = crate::api::types::Color::from_hex(&bg);
        }
        if let Some(fg) = input.text_color {
            format.foreground_color = crate::api::types::Color::from_hex(&fg);
        }
        format.bold = input.bold;
        format.italic = input.italic;

        client
            .format_cells(&input.spreadsheet_id, &input.range, format)
            .await?;

        Ok(format!("Formatted range {}", input.range))
    }

    /// Run a macro/Apps Script function
    pub async fn run_macro(&self, input: RunMacroInput) -> Result<serde_json::Value> {
        let auth = AuthManager::from_config(&self.config.auth).await?;
        let script_client = crate::api::script::ScriptClient::new(&auth)?;

        let result = script_client
            .run_function(
                &input.spreadsheet_id,
                &input.function_name,
                input.args.unwrap_or_default(),
                false, // dev_mode
            )
            .await?;

        Ok(result.as_json().unwrap_or(serde_json::Value::Null))
    }
}
