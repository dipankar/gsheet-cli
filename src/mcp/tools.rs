//! MCP tool definitions for Google Sheets operations
//!
//! This module defines the tools exposed via the MCP server.
//! Note: The actual implementation depends on the rmcp crate's API,
//! which may need to be adjusted based on the specific version used.

use crate::api::SheetsClient;
use crate::auth::AuthManager;
use crate::cache::CacheDb;
use crate::config::AppConfig;
use crate::error::Result;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Tool handler for Google Sheets operations
#[allow(dead_code)]
pub struct GSheetTools {
    config: AppConfig,
    client: Arc<Mutex<Option<SheetsClient>>>,
    cache: Arc<Mutex<Option<CacheDb>>>,
}

impl GSheetTools {
    pub fn new(config: AppConfig) -> Result<Self> {
        Ok(Self {
            config,
            client: Arc::new(Mutex::new(None)),
            cache: Arc::new(Mutex::new(None)),
        })
    }

    /// Initialize the client lazily
    async fn get_client(&self) -> Result<SheetsClient> {
        let mut client_guard = self.client.lock().await;
        if client_guard.is_none() {
            let auth = AuthManager::from_config(&self.config.auth).await?;
            *client_guard = Some(SheetsClient::new(&auth)?);
        }
        // Clone is not available, so we'll create a new client each time for now
        // In a real implementation, we'd want to share the client
        let auth = AuthManager::from_config(&self.config.auth).await?;
        SheetsClient::new(&auth)
    }

    /// Get the cache database
    #[allow(dead_code)]
    fn get_cache(&self) -> Result<CacheDb> {
        CacheDb::open(&self.config.cache)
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

// Tool implementations
impl GSheetTools {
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

/// Tool definitions for MCP registration
#[allow(dead_code)]
pub fn get_tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "read_range".to_string(),
            description: "Read values from a cell range in a Google Sheet".to_string(),
            input_schema: schemars::schema_for!(ReadRangeInput),
        },
        ToolDefinition {
            name: "write_range".to_string(),
            description: "Write values to a cell range in a Google Sheet".to_string(),
            input_schema: schemars::schema_for!(WriteRangeInput),
        },
        ToolDefinition {
            name: "list_sheets".to_string(),
            description: "List all sheets/tabs in a spreadsheet".to_string(),
            input_schema: schemars::schema_for!(ListSheetsInput),
        },
        ToolDefinition {
            name: "create_sheet".to_string(),
            description: "Create a new sheet/tab in a spreadsheet".to_string(),
            input_schema: schemars::schema_for!(CreateSheetInput),
        },
        ToolDefinition {
            name: "format_range".to_string(),
            description: "Apply formatting to a cell range".to_string(),
            input_schema: schemars::schema_for!(FormatRangeInput),
        },
        ToolDefinition {
            name: "run_macro".to_string(),
            description: "Execute a Google Apps Script function".to_string(),
            input_schema: schemars::schema_for!(RunMacroInput),
        },
    ]
}

/// Tool definition for MCP
#[allow(dead_code)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: schemars::schema::RootSchema,
}
