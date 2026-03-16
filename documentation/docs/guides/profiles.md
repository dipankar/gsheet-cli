# Working with Profiles

Profiles let you save spreadsheet IDs with friendly names, making it easy to work with multiple spreadsheets.

## Creating Profiles

### Basic Profile

```bash
gsheet config profile add mysheet --spreadsheet "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
```

### Profile with Description

```bash
gsheet config profile add sales-2024 \
  --spreadsheet "1ABC...XYZ" \
  --description "2024 Sales Data"
```

## Using Profiles

### With the -p Flag

```bash
# Read data
gsheet -p sales-2024 range get "Q1!A1:D100"

# Write data
gsheet -p sales-2024 cell set "B2" "Updated"

# Format cells
gsheet -p sales-2024 format bold "A1:Z1"
```

### Setting a Default Profile

You can set a default profile using environment variables:

```bash
# In your shell profile (~/.bashrc, ~/.zshrc)
export GSHEET_PROFILE="sales-2024"

# Now you don't need -p
gsheet sheet list
```

## Managing Profiles

### List All Profiles

```bash
gsheet config profile list
```

Output:

```
+------------+------------------------------------------+-----------------------+
| Name       | Spreadsheet ID                           | Description           |
+------------+------------------------------------------+-----------------------+
| sales-2024 | 1ABC...XYZ                               | 2024 Sales Data       |
| inventory  | 1DEF...UVW                               | Product inventory     |
| hr-data    | 1GHI...RST                               | HR information        |
+------------+------------------------------------------+-----------------------+
```

### Remove a Profile

```bash
gsheet config profile remove old-profile
```

## Profile Organization Strategies

### By Project

```bash
gsheet config profile add project-alpha --spreadsheet "..." --description "Alpha project tracking"
gsheet config profile add project-beta --spreadsheet "..." --description "Beta project data"
```

### By Environment

```bash
gsheet config profile add prod-data --spreadsheet "..." --description "Production data"
gsheet config profile add staging-data --spreadsheet "..." --description "Staging test data"
gsheet config profile add dev-data --spreadsheet "..." --description "Development sandbox"
```

### By Team

```bash
gsheet config profile add sales-team --spreadsheet "..."
gsheet config profile add marketing --spreadsheet "..."
gsheet config profile add engineering --spreadsheet "..."
```

## Profile Aliases in Shell

Create shell aliases for frequently used profiles:

```bash
# In ~/.bashrc or ~/.zshrc

# Quick access aliases
alias gsales='gsheet -p sales-2024'
alias ginv='gsheet -p inventory'

# Usage
gsales range get "A1:D10"
ginv sheet list
```

## Working with Multiple Profiles

### Copy Data Between Spreadsheets

```bash
# Export from one profile
gsheet -p source -o json range get "Data!A1:Z100" > temp.json

# Import to another
gsheet -p destination range set "Import!A1" --file temp.json
```

### Batch Operations Across Profiles

```bash
#!/bin/bash
# sync-all.sh

profiles=("sales" "inventory" "reports")

for profile in "${profiles[@]}"; do
  echo "Syncing $profile..."
  gsheet -p "$profile" cache sync
done
```

## Configuration File

Profiles are stored in your config file:

```toml
# ~/.config/gsheet-cli/config.toml

[spreadsheets.sales-2024]
id = "1ABC...XYZ"
description = "2024 Sales Data"

[spreadsheets.inventory]
id = "1DEF...UVW"
description = "Product inventory"

[spreadsheets.hr-data]
id = "1GHI...RST"
description = "HR information"
```

You can also edit this file directly.

## Best Practices

1. **Use descriptive names**: `sales-q1-2024` is better than `sheet1`
2. **Add descriptions**: They help when listing profiles
3. **Use environment variables**: Set defaults for your most-used profile
4. **Create aliases**: Save keystrokes for frequent operations
5. **Document team profiles**: Share profile names with your team

## See Also

- [config command](../commands/config.md)
- [Configuration Reference](../reference/configuration.md)
