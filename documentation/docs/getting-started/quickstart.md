# Quick Start

This guide walks you through common gsheet-cli operations. We'll use a sample spreadsheet to demonstrate the key features.

## Setup

First, ensure you've:

1. [Installed gsheet-cli](installation.md)
2. [Authenticated](authentication.md)

## Your First Commands

### Finding Your Spreadsheet ID

The spreadsheet ID is in the URL:

```
https://docs.google.com/spreadsheets/d/1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms/edit
                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
                                      This is your spreadsheet ID
```

### Reading Data

```bash
# Read a single cell
gsheet -s YOUR_SPREADSHEET_ID cell get "A1"

# Read a range
gsheet -s YOUR_SPREADSHEET_ID range get "Sheet1!A1:D10"

# Output as JSON
gsheet -s YOUR_SPREADSHEET_ID -o json range get "A1:B5"

# Output as CSV
gsheet -s YOUR_SPREADSHEET_ID -o csv range get "A1:Z100"
```

### Writing Data

```bash
# Set a single cell
gsheet -s YOUR_SPREADSHEET_ID cell set "A1" "Hello, World!"

# Set multiple values
gsheet -s YOUR_SPREADSHEET_ID range set "A1:B2" --json '[["Name","Age"],["Alice",30]]'

# Append a row
gsheet -s YOUR_SPREADSHEET_ID cell append "Sheet1" "New" "Row" "Data"
```

### Listing Sheets

```bash
# List all sheets/tabs
gsheet -s YOUR_SPREADSHEET_ID sheet list
```

Output:

```
+----+-------------+-------+---------+------+---------+
| ID | Title       | Index | Type    | Rows | Columns |
+----+-------------+-------+---------+------+---------+
| 0  | Sheet1      | 0     | GRID    | 1000 | 26      |
| 1  | Data        | 1     | GRID    | 500  | 10      |
+----+-------------+-------+---------+------+---------+
```

## Setting Up Profiles

Avoid typing the spreadsheet ID every time:

```bash
# Add a profile
gsheet config profile add mydata --spreadsheet "YOUR_SPREADSHEET_ID" --description "My main data"

# Use the profile
gsheet -p mydata range get "A1:D10"

# List profiles
gsheet config profile list
```

## Formatting Cells

```bash
# Bold the header row
gsheet -p mydata format bold "1:1"

# Set background color
gsheet -p mydata format color "A1:Z1" --bg "#4285F4" --fg "#FFFFFF"

# Apply borders
gsheet -p mydata format border "A1:D10" --style solid

# Merge header cells
gsheet -p mydata format merge "A1:D1"

# Set number format
gsheet -p mydata format number "B2:B100" --pattern "#,##0.00"
```

## Sheet Management

```bash
# Create a new sheet
gsheet -p mydata sheet create "Reports"

# Duplicate a sheet
gsheet -p mydata sheet duplicate "Sheet1" "Sheet1_Backup"

# Rename a sheet
gsheet -p mydata sheet rename "Sheet1" "Main Data"

# Freeze header row
gsheet -p mydata sheet freeze --sheet "Main Data" --rows 1

# Delete a sheet
gsheet -p mydata sheet delete "Old Sheet" --force
```

## Creating Charts

```bash
# Create a bar chart
gsheet -p mydata chart create --chart-type bar --data "A1:B10" --title "Sales by Region"

# Create a pie chart
gsheet -p mydata chart create --chart-type pie --data "A1:B5" --title "Market Share"

# List existing charts
gsheet -p mydata chart list
```

## Using the Cache

Enable caching for faster operations:

```bash
# Check cache status
gsheet cache status

# Sync with remote
gsheet cache sync

# Pull latest data
gsheet -p mydata cache pull

# Clear cache
gsheet cache clear
```

## Common Workflows

### Export Sheet to CSV

```bash
gsheet -p mydata -o csv range get "Sheet1!A:Z" > export.csv
```

### Import CSV to Sheet

```bash
gsheet -p mydata range set "Import!A1" --file data.csv
```

### Find and Replace

```bash
# Find cells matching pattern
gsheet -p mydata range find "A1:Z100" --pattern "TODO|FIXME"
```

### Batch Updates

```bash
# Update multiple cells efficiently
gsheet -p mydata range set "A1:B3" --json '[
  ["Product", "Price"],
  ["Widget", 29.99],
  ["Gadget", 49.99]
]'
```

## Next Steps

- [Command Reference](../commands/index.md) - Full command documentation
- [Working with Profiles](../guides/profiles.md) - Advanced profile usage
- [Caching System](../guides/caching.md) - Optimize performance with caching
- [MCP Server](../guides/mcp-server.md) - AI assistant integration
