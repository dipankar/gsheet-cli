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
            return Err(crate::error::Error::Usage(format!(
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

        // JSON-RPC notifications (no id) must not receive a response.
        if is_notification(&request) {
            continue;
        }

        let response = handle_rpc_request(&tools, request).await;

        writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
        stdout.flush()?;
    }

    Ok(())
}

/// Whether a request is a JSON-RPC notification (no `id`), which gets no reply.
pub fn is_notification(request: &JsonRpcRequest) -> bool {
    request.id.is_none() && request.method.starts_with("notifications/")
}

fn schema(props: Value, required: &[&str]) -> Value {
    serde_json::json!({ "type": "object", "properties": props, "required": required })
}

/// The MCP tool catalogue. Each tool maps to the CLI command noted in its
/// description so agents get the same behaviour through either interface.
pub fn tool_list() -> Value {
    let sid = serde_json::json!({"type": "string", "description": "The spreadsheet ID"});
    let range = serde_json::json!({"type": "string", "description": "Range in A1 notation, e.g. Sheet1!A1:D10"});
    let values = serde_json::json!({"type": "array", "description": "2D array of row values", "items": {"type": "array"}});
    serde_json::json!({ "tools": [
        {
            "name": "read_range",
            "description": "Read values from a cell range (CLI: range get). Always reads live from the Sheets API.",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "range": range}), &["spreadsheet_id", "range"])
        },
        {
            "name": "write_range",
            "description": "Write values to a cell range, user-entered (CLI: range set)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "range": range, "values": values}), &["spreadsheet_id", "range", "values"])
        },
        {
            "name": "append_rows",
            "description": "Append rows after the last row of data (CLI: cell append)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "range": {"type": "string", "description": "Sheet name or table range"}, "values": values}), &["spreadsheet_id", "range", "values"])
        },
        {
            "name": "clear_range",
            "description": "Clear values in a range, keeping formatting (CLI: range clear)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "range": range}), &["spreadsheet_id", "range"])
        },
        {
            "name": "find_in_range",
            "description": "Find cells whose value matches a regular expression (CLI: range find)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "range": range, "pattern": {"type": "string", "description": "Regular expression"}}), &["spreadsheet_id", "range", "pattern"])
        },
        {
            "name": "list_sheets",
            "description": "List all sheets/tabs in a spreadsheet (CLI: sheet list)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid}), &["spreadsheet_id"])
        },
        {
            "name": "create_sheet",
            "description": "Create a new sheet/tab (CLI: sheet create)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "title": {"type": "string", "description": "Name for the new sheet"}}), &["spreadsheet_id", "title"])
        },
        {
            "name": "rename_sheet",
            "description": "Rename a sheet/tab (CLI: sheet rename)",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "title": {"type": "string"}, "new_title": {"type": "string"}}), &["spreadsheet_id", "title", "new_title"])
        },
        {
            "name": "delete_sheet",
            "description": "Delete a sheet/tab by title (CLI: sheet delete --yes). Irreversible.",
            "inputSchema": schema(serde_json::json!({"spreadsheet_id": sid, "title": {"type": "string"}}), &["spreadsheet_id", "title"])
        },
        {
            "name": "format_range",
            "description": "Apply background/text colour, bold or italic to a range (CLI: format)",
            "inputSchema": schema(serde_json::json!({
                "spreadsheet_id": sid,
                "range": range,
                "background_color": {"type": "string", "description": "Hex color like #FF0000"},
                "text_color": {"type": "string", "description": "Hex color like #000000"},
                "bold": {"type": "boolean"},
                "italic": {"type": "boolean"}
            }), &["spreadsheet_id", "range"])
        },
        {
            "name": "run_macro",
            "description": "Execute a Google Apps Script function (CLI: script run). spreadsheet_id is the Apps Script project (script) ID.",
            "inputSchema": schema(serde_json::json!({
                "spreadsheet_id": {"type": "string", "description": "Apps Script project ID"},
                "function_name": {"type": "string"},
                "args": {"type": "array"}
            }), &["spreadsheet_id", "function_name"])
        }
    ]})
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
        "tools/list" => Ok(tool_list()),
        "tools/call" => {
            let params = request.params.unwrap_or(Value::Null);
            handle_tool_call(tools, params).await
        }
        "ping" => Ok(serde_json::json!({})),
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

fn text_result(text: String) -> Value {
    serde_json::json!({ "content": [{ "type": "text", "text": text }] })
}

fn json_result<T: Serialize>(value: &T) -> Value {
    text_result(serde_json::to_string_pretty(value).unwrap_or_default())
}

/// Tool execution failures are reported as an MCP tool result with
/// `isError: true` and the same JSON error envelope the CLI prints, so agents
/// can read the error code (e.g. `rate_limited`, `not_found`) and hint.
fn tool_error(err: &crate::error::Error) -> Value {
    serde_json::json!({
        "content": [{ "type": "text", "text": err.to_json().to_string() }],
        "isError": true
    })
}

fn parse_args<T: serde::de::DeserializeOwned>(
    arguments: Value,
) -> std::result::Result<T, JsonRpcError> {
    serde_json::from_value(arguments).map_err(|e| JsonRpcError {
        code: -32602,
        message: format!("Invalid arguments: {}", e),
    })
}

async fn handle_tool_call(
    tools: &GSheetTools,
    params: Value,
) -> std::result::Result<Value, JsonRpcError> {
    use super::tools::*;

    let tool_name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| JsonRpcError {
            code: -32602,
            message: "Missing tool name".to_string(),
        })?
        .to_string();

    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or(Value::Object(serde_json::Map::new()));

    let outcome: crate::error::Result<Value> = match tool_name.as_str() {
        "read_range" => tools
            .read_range(parse_args::<ReadRangeInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "write_range" => tools
            .write_range(parse_args::<WriteRangeInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "append_rows" => tools
            .append_rows(parse_args::<AppendRowsInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "clear_range" => tools
            .clear_range(parse_args::<ClearRangeInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "find_in_range" => tools
            .find_in_range(parse_args::<FindInRangeInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "list_sheets" => tools
            .list_sheets(parse_args::<ListSheetsInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "create_sheet" => tools
            .create_sheet(parse_args::<CreateSheetInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "rename_sheet" => tools
            .rename_sheet(parse_args::<RenameSheetInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "delete_sheet" => tools
            .delete_sheet(parse_args::<DeleteSheetInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        "format_range" => tools
            .format_range(parse_args::<FormatRangeInput>(arguments)?)
            .await
            .map(text_result),
        "run_macro" => tools
            .run_macro(parse_args::<RunMacroInput>(arguments)?)
            .await
            .map(|r| json_result(&r)),
        _ => {
            return Err(JsonRpcError {
                code: -32601,
                message: format!("Unknown tool: {}", tool_name),
            })
        }
    };

    Ok(outcome.unwrap_or_else(|e| tool_error(&e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools() -> GSheetTools {
        GSheetTools::new(AppConfig::default()).unwrap()
    }

    #[test]
    fn notifications_get_no_reply() {
        let req: JsonRpcRequest =
            serde_json::from_str(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .unwrap();
        assert!(is_notification(&req));
        let req: JsonRpcRequest =
            serde_json::from_str(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#).unwrap();
        assert!(!is_notification(&req));
    }

    #[tokio::test]
    async fn every_listed_tool_is_dispatched() {
        let list = tool_list();
        let names: Vec<String> = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert!(names.len() >= 11);
        for name in names {
            // Empty arguments must fail argument validation, not "unknown tool".
            let err =
                handle_tool_call(&tools(), serde_json::json!({"name": name, "arguments": {}}))
                    .await
                    .expect_err("missing arguments should be rejected");
            assert_eq!(err.code, -32602, "tool {} not dispatched", name);
        }
    }

    #[tokio::test]
    async fn unknown_tool_is_method_not_found() {
        let err = handle_tool_call(&tools(), serde_json::json!({"name": "nope"}))
            .await
            .unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[test]
    fn tool_errors_carry_the_cli_error_envelope() {
        let v = tool_error(&crate::error::Error::api(429, "Quota exceeded"));
        assert_eq!(v["isError"], true);
        let inner: Value = serde_json::from_str(v["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(inner["error"]["code"], "rate_limited");
    }
}
