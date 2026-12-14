# MCP Server

gsheet-cli includes an MCP (Model Context Protocol) server that exposes Google Sheets tools to AI assistants like Claude.

## What is MCP?

The Model Context Protocol is an open standard for connecting AI assistants to external tools and data sources. With gsheet-cli's MCP server, you can:

- Let Claude read and write to Google Sheets
- Automate spreadsheet tasks through natural language
- Build AI-powered workflows with spreadsheet data

## Starting the Server

### Basic Usage (stdio)

```bash
gsheet mcp
```

This starts the server in stdio mode, suitable for direct integration with Claude Desktop.

### HTTP Transport

```bash
gsheet mcp --transport http --port 8080
```

Starts an HTTP server on port 8080.

## Available Tools

The MCP server exposes these tools:

| Tool | Description | CLI equivalent |
|------|-------------|----------------|
| `read_range` | Read values from a cell range (always live) | `range get` |
| `write_range` | Write values to a cell range | `range set` |
| `append_rows` | Append rows after the last row of data | `cell append` |
| `clear_range` | Clear values, keeping formatting | `range clear` |
| `find_in_range` | Find cells matching a regex (absolute cell refs) | `range find` |
| `list_sheets` | List all sheets in a spreadsheet | `sheet list` |
| `create_sheet` | Create a new sheet | `sheet create` |
| `rename_sheet` | Rename a sheet | `sheet rename` |
| `delete_sheet` | Delete a sheet (irreversible) | `sheet delete --yes` |
| `format_range` | Apply colours, bold or italic to a range | `format` |
| `run_macro` | Execute a Google Apps Script function | `script run` |

Tool results are JSON text. When a call fails (for example not found, no
access, quota exceeded after retries) the result has `isError: true` and its
text is the same JSON error object the CLI prints with `-o json`, e.g.
`{"error":{"code":"rate_limited","message":"...","hint":"..."}}`. Malformed
arguments are rejected with JSON-RPC error `-32602`.

The server never starts an interactive OAuth flow: run `gsheet auth login`
first (or configure a service account). Logs go to stderr, so stdout carries
only JSON-RPC messages. Writes invalidate the local cache exactly like the CLI.

### Tool Parameters

#### read_range

```json
{
  "spreadsheet_id": "1ABC...XYZ",
  "range": "Sheet1!A1:D10"
}
```

#### write_range

```json
{
  "spreadsheet_id": "1ABC...XYZ",
  "range": "Sheet1!A1:B2",
  "values": [["Header1", "Header2"], ["Value1", "Value2"]]
}
```

#### list_sheets

```json
{
  "spreadsheet_id": "1ABC...XYZ"
}
```

#### create_sheet

```json
{
  "spreadsheet_id": "1ABC...XYZ",
  "title": "New Sheet"
}
```

#### append_rows / clear_range / find_in_range

```json
{"spreadsheet_id": "1ABC...XYZ", "range": "Sheet1", "values": [["a", 1]]}
{"spreadsheet_id": "1ABC...XYZ", "range": "Sheet1!A2:D100"}
{"spreadsheet_id": "1ABC...XYZ", "range": "Sheet1!A1:Z100", "pattern": "error|warning"}
```

#### rename_sheet / delete_sheet

```json
{"spreadsheet_id": "1ABC...XYZ", "title": "Old", "new_title": "New"}
{"spreadsheet_id": "1ABC...XYZ", "title": "Scratch"}
```

#### format_range

```json
{
  "spreadsheet_id": "1ABC...XYZ",
  "range": "A1:D1",
  "background_color": "#4285F4",
  "text_color": "#FFFFFF",
  "bold": true
}
```

#### run_macro

```json
{
  "spreadsheet_id": "SCRIPT_ID",
  "function_name": "myFunction",
  "args": ["param1", 42]
}
```

## Claude Desktop Integration

### Configuration

Add gsheet-cli to Claude Desktop's MCP configuration:

**macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`

**Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

**Linux**: `~/.config/claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "gsheet": {
      "command": "gsheet",
      "args": ["mcp"],
      "env": {
        "GSHEET_CONFIG": "/path/to/config.toml"
      }
    }
  }
}
```

### Verify Integration

1. Restart Claude Desktop
2. Look for the gsheet tools in the tools menu
3. Ask Claude to interact with a spreadsheet

### Example Conversations

**Reading data:**
> "Read the data from cells A1 to D10 in my sales spreadsheet (ID: 1ABC...XYZ)"

**Writing data:**
> "Add a new row to Sheet1 with values: Product A, $29.99, 100"

**Formatting:**
> "Make the header row bold and add a blue background"

**Analysis:**
> "Read the sales data and summarize the top 5 products by revenue"

## Custom Integrations

### Node.js Client

```javascript
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { spawn } from "child_process";

const transport = new StdioClientTransport({
  command: "gsheet",
  args: ["mcp"]
});

const client = new Client({
  name: "my-client",
  version: "1.0.0"
}, {
  capabilities: {}
});

await client.connect(transport);

// List tools
const tools = await client.listTools();

// Call a tool
const result = await client.callTool({
  name: "read_range",
  arguments: {
    spreadsheet_id: "1ABC...XYZ",
    range: "Sheet1!A1:D10"
  }
});
```

### Python Client

```python
import subprocess
import json

def call_gsheet_mcp(tool_name, arguments):
    request = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    }

    proc = subprocess.Popen(
        ["gsheet", "mcp"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE
    )

    response = proc.communicate(json.dumps(request).encode())[0]
    return json.loads(response)

# Read data
result = call_gsheet_mcp("read_range", {
    "spreadsheet_id": "1ABC...XYZ",
    "range": "Sheet1!A1:D10"
})
```

## Security Considerations

### Authentication

The MCP server uses the same authentication as the CLI. Ensure you've authenticated before starting the server:

```bash
gsheet auth login
gsheet mcp
```

### Permissions

The server has access to all spreadsheets your authenticated account can access. Consider:

- Using a service account with limited permissions
- Only sharing necessary spreadsheets with the service account
- Running in a sandboxed environment for untrusted clients

### Network Security

For HTTP transport:

- Use localhost only unless you need remote access
- Consider adding TLS for production deployments
- Implement additional authentication if exposed to network

## Troubleshooting

### "Not authenticated" error

```bash
gsheet auth status
# If not authenticated:
gsheet auth login
```

### Tool not found

Ensure gsheet is in your PATH:

```bash
which gsheet
```

### Connection refused

Check the server is running:

```bash
# In another terminal
gsheet mcp

# Test with curl (for HTTP transport)
curl http://localhost:8080/health
```

## See Also

- [MCP Specification](https://modelcontextprotocol.io/)
- [Claude Desktop](https://claude.ai/download)
- [script command](../commands/script.md) - Run Apps Script functions
