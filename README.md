# gsheet-cli

A command-line interface and MCP server for Google Sheets that reads, writes and formats spreadsheets, with a local DuckDB cache for repeated reads.

Unofficial. Not affiliated with or endorsed by Google.

[![crates.io](https://img.shields.io/crates/v/gsheet-cli.svg)](https://crates.io/crates/gsheet-cli)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

- **Sheets API v4 commands**: `sheet`, `cell`, `range` and `format` with A1 notation.
- **Charts and pivots**: 14 chart types (line, bar, column, pie, area, scatter, combo, bubble, candlestick, histogram, treemap, scorecard, waterfall, org) and pivot tables.
- **Apps Script**: manage script projects, versions and deployments, and run functions.
- **Local cache**: DuckDB cache with `cache sync`, `pull` and `push`.
- **Auth**: OAuth 2.0 (interactive) or a service account for automation.
- **MCP server**: `gsheet mcp` exposes read, write, format and script tools to MCP clients.
- **Output**: table, JSON or CSV; named spreadsheet profiles; shell completions.

## Install

```bash
# From crates.io (installs the `gsheet` binary)
cargo install gsheet-cli

# Latest from GitHub
cargo install --git https://github.com/dipankar/gsheet-cli
```

Build from source:

```bash
git clone https://github.com/dipankar/gsheet-cli
cd gsheet-cli
cargo build --release
# binary: target/release/gsheet
```

`install.sh` wraps the source build (installs Rust if missing, optional shell completions):

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gsheet-cli/main/install.sh | bash
```

## Quick start

### 1. Authenticate

```bash
# Interactive OAuth (opens browser)
gsheet auth login

# Or use a service account
gsheet auth login --service-account /path/to/key.json
```

### 2. Set up a profile

```bash
gsheet config profile add mysheet --spreadsheet "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
```

### 3. Use it

```bash
# List sheets
gsheet -p mysheet sheet list

# Read a range
gsheet -p mysheet range get "Sheet1!A1:D10"

# Write values
gsheet -p mysheet cell set "A1" "Hello, World!"
```

## Usage

### Working with data

```bash
# Get cell value
gsheet -s SPREADSHEET_ID cell get "B2"

# Set range from JSON
gsheet -s SPREADSHEET_ID range set "A1:B2" --json '[["Name","Age"],["Alice",30]]'

# Append row to sheet
gsheet -s SPREADSHEET_ID cell append "Sheet1" "John" "Doe" "john@example.com"

# Find cells matching pattern
gsheet -s SPREADSHEET_ID range find "A1:Z100" --pattern "error|warning"
```

### Sheet management

```bash
# Create a new sheet
gsheet -s SPREADSHEET_ID sheet create "Q1 Report"

# Duplicate sheet
gsheet -s SPREADSHEET_ID sheet duplicate "Template" "January"

# Freeze header row
gsheet -s SPREADSHEET_ID sheet freeze --sheet "Data" --rows 1

# Set tab color
gsheet -s SPREADSHEET_ID sheet tab-color "Important" --color "#FF0000"
```

### Formatting

```bash
# Bold headers
gsheet -s SPREADSHEET_ID format bold "A1:Z1"

# Set background color
gsheet -s SPREADSHEET_ID format color "A1:D1" --bg "#4285F4" --fg "#FFFFFF"

# Apply borders
gsheet -s SPREADSHEET_ID format border "A1:D10" --style solid --color "#000000"

# Merge cells
gsheet -s SPREADSHEET_ID format merge "A1:D1"

# Number format
gsheet -s SPREADSHEET_ID format number "B2:B100" --pattern "#,##0.00"
```

### Charts

```bash
# Create a column chart
gsheet -s SPREADSHEET_ID chart create --chart-type column --data "A1:B10" --title "Sales"

# Create a pie chart
gsheet -s SPREADSHEET_ID chart create --chart-type pie --data "A1:B5" --title "Distribution"

# Create a bubble chart
gsheet -s SPREADSHEET_ID chart bubble --x-data "A1:A10" --y-data "B1:B10" --sizes "C1:C10"
```

### Pivot tables

```bash
# Create pivot table
gsheet -s SPREADSHEET_ID pivot create \
  --source "Data!A1:E1000" \
  --anchor "Pivot!A1" \
  --rows "0" \
  --values "2:SUM,3:AVERAGE"

# Refresh pivot table
gsheet -s SPREADSHEET_ID pivot refresh "Pivot!A1"
```

### Apps Script

```bash
# Run a function
gsheet script run SCRIPT_ID "myFunction" --args '["param1", 42]'

# Create and deploy
gsheet script create --title "My Script" --parent-id SPREADSHEET_ID
gsheet script version create SCRIPT_ID --description "Initial release"
gsheet script deploy create SCRIPT_ID --version 1
```

### Configuration

Configuration is stored in `~/.config/gsheet-cli/config.toml`:

```toml
[auth]
method = "oauth"
token_cache_path = "~/.config/gsheet-cli/tokens"

[cache]
enabled = true
ttl_seconds = 300
auto_sync = true

[output]
format = "table"
color = "auto"

[spreadsheets.mysheet]
id = "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
description = "My main spreadsheet"
```

### Global flags

| Flag | Description |
|------|-------------|
| `-s, --spreadsheet <ID>` | Spreadsheet ID |
| `-p, --profile <NAME>` | Use named profile |
| `-o, --output <FORMAT>` | Output format: table, json, csv |
| `-c, --config <PATH>` | Custom config file |
| `--no-cache` | Bypass cache |
| `-q, --quiet` | Suppress output |
| `-v, -vv, -vvv` | Increase verbosity |

### MCP server

Start the MCP server for AI assistant integration:

```bash
# stdio transport (default)
gsheet mcp

# HTTP transport
gsheet mcp --transport http --port 8080
```

MCP tools:

| Tool | Description |
|------|-------------|
| `read_range` | Read values from a range |
| `write_range` | Write values to a range |
| `list_sheets` | List all sheets |
| `create_sheet` | Create a new sheet |
| `format_range` | Apply formatting |
| `run_macro` | Execute Apps Script function |

Claude Desktop config:

```json
{
  "mcpServers": {
    "gsheet": {
      "command": "gsheet",
      "args": ["mcp"]
    }
  }
}
```

### Command reference

| Command | Description |
|---------|-------------|
| `auth` | Authentication management |
| `sheet` | Sheet/tab operations |
| `cell` | Single cell operations |
| `range` | Range operations |
| `format` | Cell formatting |
| `chart` | Chart operations |
| `pivot` | Pivot table operations |
| `script` | Apps Script management |
| `cache` | Cache management |
| `config` | Configuration management |
| `mcp` | Start MCP server |
| `completions` | Generate shell completions |

Run `gsheet <command> --help` for detailed usage.

### Shell completions

```bash
# Bash
gsheet completions bash > ~/.local/share/bash-completion/completions/gsheet

# Zsh
gsheet completions zsh > ~/.zfunc/_gsheet

# Fish
gsheet completions fish > ~/.config/fish/completions/gsheet.fish

# PowerShell
gsheet completions powershell > $PROFILE.CurrentUserAllHosts
```

## Documentation

Full documentation (getting started, authentication, every command, caching, MCP, scripting) is in [`documentation/docs/`](documentation/docs/). Preview it locally with `mkdocs serve` from the `documentation/` directory.

## License

MIT. See [LICENSE](LICENSE).
