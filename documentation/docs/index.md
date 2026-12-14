# gsheet-cli

**A CLI for Google Sheets with local DuckDB caching and MCP server support**

Unofficial. Not affiliated with or endorsed by Google.

---

## What is gsheet-cli?

gsheet-cli is a command-line interface for managing Google Sheets through the Google Sheets API v4. It covers sheets, cells, ranges, formatting, charts and pivot tables, plus local caching, Apps Script management, and AI assistant integration via MCP.

## Key Features

<div class="grid cards" markdown>

- :material-table: **Full Sheets API**

  Read, write, and format cells and ranges using familiar A1 notation

- :material-chart-bar: **14 Chart Types**

  Create line, bar, pie, scatter, bubble, candlestick charts and more

- :material-table-pivot: **Pivot Tables**

  Create, update, and refresh pivot tables programmatically

- :material-script: **Apps Script**

  Manage script projects, versions, deployments, and execution

- :material-database: **Local Caching**

  DuckDB-powered offline access with bi-directional sync

- :material-key: **Dual Authentication**

  OAuth 2.0 for interactive use or service accounts for automation

- :material-robot: **MCP Server**

  Expose tools for Claude and other AI assistants

- :material-code-json: **Multiple Outputs**

  Table, JSON, or CSV output formats

</div>

## Quick Example

```bash
# Authenticate
gsheet auth login

# Read data from a spreadsheet
gsheet -s SPREADSHEET_ID range get "Sheet1!A1:D10"

# Write data
gsheet -s SPREADSHEET_ID cell set "A1" "Hello, World!"

# Format cells
gsheet -s SPREADSHEET_ID format bold "A1:Z1"
gsheet -s SPREADSHEET_ID format color "A1:Z1" --bg "#4285F4"
```

## Getting Started

1. [Install gsheet-cli](getting-started/installation.md)
2. [Set up authentication](getting-started/authentication.md)
3. [Follow the quick start guide](getting-started/quickstart.md)

## Commands Overview

| Command | Description |
|---------|-------------|
| [`auth`](commands/auth.md) | Authentication management |
| [`sheet`](commands/sheet.md) | Sheet/tab operations |
| [`cell`](commands/cell.md) | Single cell operations |
| [`range`](commands/range.md) | Range operations |
| [`format`](commands/format.md) | Cell formatting |
| [`chart`](commands/chart.md) | Chart operations |
| [`pivot`](commands/pivot.md) | Pivot table operations |
| [`script`](commands/script.md) | Apps Script management |
| [`cache`](commands/cache.md) | Cache management |
| [`config`](commands/config.md) | Configuration management |

## License

gsheet-cli is released under the MIT License.
