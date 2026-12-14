# Command Reference

gsheet-cli provides a comprehensive set of commands for managing Google Sheets.

## Global Flags

These flags are available on all commands:

| Flag | Short | Description |
|------|-------|-------------|
| `--spreadsheet <ID>` | `-s` | Spreadsheet ID to operate on |
| `--profile <NAME>` | `-p` | Use a named profile |
| `--output <FORMAT>` | `-o` | Output format: `table`, `json`, `csv` |
| `--config <PATH>` | `-c` | Custom config file path |
| `--no-cache` | | Accepted for compatibility; reads are always live |
| `--quiet` | `-q` | Suppress non-essential output |
| `--verbose` | `-v` | Increase verbosity (`-vv`, `-vvv`) |

## Commands

### Data Operations

| Command | Description |
|---------|-------------|
| [`cell`](cell.md) | Single cell operations (get, set, clear, append) |
| [`range`](range.md) | Range operations (get, set, clear, find) |

### Sheet Management

| Command | Description |
|---------|-------------|
| [`sheet`](sheet.md) | Sheet/tab operations (create, delete, rename, etc.) |
| [`format`](format.md) | Cell formatting (colors, fonts, borders, etc.) |
| [`chart`](chart.md) | Chart operations (create, update, delete) |
| [`pivot`](pivot.md) | Pivot table operations |

### Apps Script

| Command | Description |
|---------|-------------|
| [`script`](script.md) | Apps Script project management |

### System

| Command | Description |
|---------|-------------|
| [`auth`](auth.md) | Authentication management |
| [`cache`](cache.md) | Local cache management |
| [`config`](config.md) | Configuration management |

## Getting Help

Get help for any command:

```bash
# General help
gsheet --help

# Command-specific help
gsheet sheet --help

# Subcommand help
gsheet sheet create --help
```

## Examples

### Quick Operations

```bash
# Read a cell
gsheet -s ID cell get "A1"

# Write to a range
gsheet -s ID range set "A1:B2" --json '[["a","b"],["c","d"]]'

# Format cells
gsheet -s ID format bold "A1:Z1"
```

### Using Profiles

```bash
# Add a profile
gsheet config profile add mysheet --spreadsheet "YOUR_ID"

# Use the profile
gsheet -p mysheet sheet list
```

### Output Formats

```bash
# Table output (default)
gsheet -p mysheet range get "A1:D10"

# JSON output
gsheet -p mysheet -o json range get "A1:D10"

# CSV output
gsheet -p mysheet -o csv range get "A1:D10" > data.csv
```
