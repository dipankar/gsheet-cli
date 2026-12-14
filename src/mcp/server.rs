//! MCP server implementation
//!
//! Note: This is a simplified MCP server implementation.
//! The full rmcp SDK integration would require matching the exact API version.

use crate::cli::args::{Cli, McpArgs};
use crate::config::AppConfig;
use crate::error::Result;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, BufRead, Write};

use super::tools::GSheetTools;

/// Run the MCP server
pub async fn run(args: McpArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;

    tracing::info!("Starting MCP server with transport: {}", args.transport);

    match args.transport.as_str() {
        "stdio" => {
            run_stdio_server(config).await?;
        }
        "http" | "sse" => {
            let server = super::http_transport::HttpMcpServer::new(config, args.port)?;
            server.run().await?;
        }
        _ => {
            return Err(crate::error::Error::Other(format!(
                "Unknown transport: {}. Use 'stdio', 'http', or 'sse'",
                args.transport
            )));
        }
    }

    Ok(())
}

/// JSON-RPC request structure
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

/// JSON-RPC response structure
#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
}

async fn run_stdio_server(config: AppConfig) -> Result<()> {
    let tools = GSheetTools::new(config)?;

    eprintln!("gsheet-cli MCP server ready (stdio transport)");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                continue;
            }
        };

        if line.is_empty() {
            continue;
        }

        let request: JsonRpcRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                let response = JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: None,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32700,
                        message: format!("Parse error: {}", e),
                    }),
                };
                writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
                stdout.flush()?;
                continue;
            }
        };

        let response = handle_rpc_request(&tools, request).await;

        writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
        stdout.flush()?;
    }

    Ok(())
}

/// Handle a JSON-RPC request (used by both stdio and HTTP transports)
pub async fn handle_rpc_request(tools: &GSheetTools, request: JsonRpcRequest) -> JsonRpcResponse {
    let result = match request.method.as_str() {
        "initialize" => Ok(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "serverInfo": {
                "name": "gsheet-cli",
                "version": env!("CARGO_PKG_VERSION")
            }
        })),
        "tools/list" => Ok(serde_json::json!({
            "tools": [
                {
                    "name": "read_range",
                    "description": "Read values from a cell range in a Google Sheet",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string", "description": "The spreadsheet ID"},
                            "range": {"type": "string", "description": "The range in A1 notation"}
                        },
                        "required": ["spreadsheet_id", "range"]
                    }
                },
                {
                    "name": "write_range",
                    "description": "Write values to a cell range in a Google Sheet",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string", "description": "The spreadsheet ID"},
                            "range": {"type": "string", "description": "The range in A1 notation"},
                            "values": {"type": "array", "description": "2D array of values to write"}
                        },
                        "required": ["spreadsheet_id", "range", "values"]
                    }
                },
                {
                    "name": "list_sheets",
                    "description": "List all sheets/tabs in a spreadsheet",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string", "description": "The spreadsheet ID"}
                        },
                        "required": ["spreadsheet_id"]
                    }
                },
                {
                    "name": "create_sheet",
                    "description": "Create a new sheet/tab",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string", "description": "The spreadsheet ID"},
                            "title": {"type": "string", "description": "Name for the new sheet"}
                        },
                        "required": ["spreadsheet_id", "title"]
                    }
                },
                {
                    "name": "format_range",
                    "description": "Apply formatting to a cell range",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string"},
                            "range": {"type": "string"},
                            "background_color": {"type": "string", "description": "Hex color like #FF0000"},
                            "text_color": {"type": "string"},
                            "bold": {"type": "boolean"},
                            "italic": {"type": "boolean"}
                        },
                        "required": ["spreadsheet_id", "range"]
                    }
                },
                {
                    "name": "run_macro",
                    "description": "Execute a Google Apps Script function",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "spreadsheet_id": {"type": "string"},
                            "function_name": {"type": "string"},
                            "args": {"type": "array"}
                        },
                        "required": ["spreadsheet_id", "function_name"]
                    }
                }
            ]
        })),
        "tools/call" => {
            let params = request.params.unwrap_or(Value::Null);
            handle_tool_call(tools, params).await
        }
        "notifications/initialized" | "ping" => Ok(serde_json::json!({})),
        _ => Err(JsonRpcError {
            code: -32601,
            message: format!("Method not found: {}", request.method),
        }),
    };

    match result {
        Ok(value) => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(value),
            error: None,
        },
        Err(err) => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: None,
            error: Some(err),
        },
    }
}

async fn handle_tool_call(
    tools: &GSheetTools,
    params: Value,
) -> std::result::Result<Value, JsonRpcError> {
    let tool_name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| JsonRpcError {
            code: -32602,
            message: "Missing tool name".to_string(),
        })?;

    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or(Value::Object(serde_json::Map::new()));

    match tool_name {
        "read_range" => {
            let input: super::tools::ReadRangeInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.read_range(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                }]
            }))
        }
        "write_range" => {
            let input: super::tools::WriteRangeInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.write_range(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": format!("Updated {} cells in {}", result.updated_cells, result.updated_range)
                }]
            }))
        }
        "list_sheets" => {
            let input: super::tools::ListSheetsInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.list_sheets(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                }]
            }))
        }
        "create_sheet" => {
            let input: super::tools::CreateSheetInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.create_sheet(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": format!("Created sheet '{}' with ID {}", result.title, result.id)
                }]
            }))
        }
        "format_range" => {
            let input: super::tools::FormatRangeInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.format_range(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": result
                }]
            }))
        }
        "run_macro" => {
            let input: super::tools::RunMacroInput =
                serde_json::from_value(arguments).map_err(|e| JsonRpcError {
                    code: -32602,
                    message: e.to_string(),
                })?;

            let result = tools.run_macro(input).await.map_err(|e| JsonRpcError {
                code: -32000,
                message: e.to_string(),
            })?;

            Ok(serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                }]
            }))
        }
        _ => Err(JsonRpcError {
            code: -32601,
            message: format!("Unknown tool: {}", tool_name),
        }),
    }
}
