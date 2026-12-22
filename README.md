# gsheet-cli

A command-line interface and MCP server for Google Sheets that reads, writes and formats spreadsheets, with an optional local DuckDB snapshot you can query offline.

Unofficial. Not affiliated with or endorsed by Google.

[![crates.io](https://img.shields.io/crates/v/gsheet-cli.svg)](https://crates.io/crates/gsheet-cli)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

- **Sheets API v4 commands**: `sheet`, `cell`, `range` and `format` with A1 notation.
- **Charts and pivots**: 14 chart types (line, bar, column, pie, area, scatter, combo, bubble, candlestick, histogram, treemap, scorecard, waterfall, org) and pivot tables.
- **Apps Script**: manage script projects, versions and deployments, and run functions.
- **Local snapshot**: `cache pull`/`push`/`sync` into DuckDB. Reads always hit the API; every write invalidates the snapshot, so it is never silently stale.
- **Auth**: OAuth 2.0 (interactive) or a service account for automation.
- **MCP server**: `gsheet mcp` exposes the core read, write, sheet, format and script operations as MCP tools.
- **Agent-friendly**: JSON output, JSON errors and stable exit codes; automatic retry with backoff on Sheets API quota (429) and transient errors.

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

Configuration is stored in `~/.config/gsheet-cli/config.toml` on Linux (the platform config directory elsewhere) and written with mode 0600:

```toml
[auth]
method = "oauth"            # or "service_account"
# service_account_key_path = "/path/to/key.json"

[cache]
enabled = true
ttl_seconds = 300

[output]
format = "table"
color = "auto"

[spreadsheets.mysheet]
id = "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
name = "My main spreadsheet"
```

### Global flags

| Flag | Env var | Description |
|------|---------|-------------|
| `-s, --spreadsheet <ID>` | `GSHEET_SPREADSHEET` | Spreadsheet ID |
| `-p, --profile <NAME>` | `GSHEET_PROFILE` | Use named profile |
| `-o, --output <FORMAT>` | `GSHEET_OUTPUT` | `table`, `json` or `csv` (default: config `output.format`, else `table`) |
| `-c, --config <PATH>` | `GSHEET_CONFIG` | Custom config file |
| `--no-cache` | | Accepted for compatibility; reads are always live |
| `-q, --quiet` | | Suppress success and progress messages |
| `-v, -vv, -vvv` | `RUST_LOG` | Log verbosity (logs go to stderr) |

Other environment variables: `GSHEET_SERVICE_ACCOUNT_KEY` (service-account key file; overrides the config),
`GOOGLE_APPLICATION_CREDENTIALS` (used only when the config sets up no credentials),
`GSHEET_MAX_RETRIES` (default 4) and `GSHEET_TIMEOUT_SECS` (per-call limit including retries, default 120).

### Scripting and agents

stdout carries only the result; logs, progress and prompts go to stderr. With `-o json`, mutating
commands print `{"status":"ok","message":"..."}` and failures print one JSON object on stderr:

```json
{"error": {"code": "not_found", "message": "Google Sheets API error: Requested entity was not found.", "hint": "Check the spreadsheet ID and sheet name", "http_status": 404}}
```

| Exit code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | General or API error (including 5xx after retries) |
| 2 | Usage error: bad arguments or input, HTTP 400 |
| 3 | Auth or config error: not logged in, HTTP 401/403 |
| 4 | Not found: HTTP 404, unknown sheet |
| 5 | Rate limited: HTTP 429 still failing after retries |
| 6 | Network error or timeout |

429 responses are retried for every call (Google rejects them before doing any work), honouring
`Retry-After`, otherwise with exponential backoff and jitter. 502/503/504 and dropped connections are
retried only for idempotent calls (reads, `values.update`, `values.clear`); appends and structural
batch updates are never replayed. `sheet delete` needs `--yes` when stdin is not a terminal, and
non-interactive commands never start a browser login: run `gsheet auth login` first.

### MCP server

Start the MCP server for AI assistant integration:

```bash
# stdio transport (default)
gsheet mcp

# HTTP transport
gsheet mcp --transport http --port 8080
```

MCP tools (each mirrors a CLI command):

| Tool | CLI equivalent |
|------|----------------|
| `read_range` | `range get` |
| `write_range` | `range set` |
| `append_rows` | `cell append` |
| `clear_range` | `range clear` |
| `find_in_range` | `range find` |
| `list_sheets` | `sheet list` |
| `create_sheet` | `sheet create` |
| `rename_sheet` | `sheet rename` |
| `delete_sheet` | `sheet delete --yes` |
| `format_range` | `format` (colours, bold, italic) |
| `run_macro` | `script run` |

Tool failures come back as results with `isError: true` and the same JSON error object the CLI prints.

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

## Releasing

1. Move the `[Unreleased]` entries in `CHANGELOG.md` into a new `## [X.Y.Z] - YYYY-MM-DD` section.
2. Tag the release and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. The release workflow creates the GitHub Release with that CHANGELOG section as its notes. If the section is missing, the workflow fails.

## License

MIT. See [LICENSE](LICENSE).
