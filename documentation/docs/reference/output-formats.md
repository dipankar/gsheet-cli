# Output Formats

gsheet-cli supports three output formats: table, JSON, and CSV.

## Selecting Output Format

### Command Line

```bash
# Table format (default)
gsheet -o table range get "A1:D10"

# JSON format
gsheet -o json range get "A1:D10"

# CSV format
gsheet -o csv range get "A1:D10"
```

### Configuration

Set default in config:

```toml
[output]
format = "json"
```

### Environment Variable

```bash
export GSHEET_OUTPUT=json
```

## Table Format

Human-readable tabular output, best for interactive use.

### Example

```bash
gsheet -o table range get "Sheet1!A1:C3"
```

Output:

```
+-------+-----+------------+
| Name  | Age | Email      |
+-------+-----+------------+
| Alice | 30  | alice@x.co |
| Bob   | 25  | bob@x.co   |
+-------+-----+------------+
```

### Features

- Automatic column width adjustment
- Header row detection
- Unicode border characters
- Color support (configurable)

### Configuration

```toml
[output]
format = "table"
color = "auto"       # auto, always, never
show_headers = true
```

## JSON Format

Structured JSON output, best for scripting and data processing.

### Example

```bash
gsheet -o json range get "Sheet1!A1:C3"
```

Output:

```json
[
  ["Name", "Age", "Email"],
  ["Alice", "30", "alice@x.co"],
  ["Bob", "25", "bob@x.co"]
]
```

### Processing with jq

```bash
# Get first column
gsheet -o json range get "A1:C10" | jq '.[1:] | .[] | .[0]'

# Filter rows
gsheet -o json range get "A1:C10" | jq '.[] | select(.[1] | tonumber > 25)'

# Convert to objects
gsheet -o json range get "A1:C10" | jq '
  .[0] as $headers |
  .[1:] | map(
    . as $row |
    reduce range(length) as $i ({}; . + {($headers[$i]): $row[$i]})
  )
'
```

### Structure

| Command | JSON Structure |
|---------|----------------|
| `range get` | 2D array `[[row1], [row2], ...]` |
| `cell get` | 2D array with single cell `[["value"]]` |
| `sheet list` | Array of objects `[{id, title, ...}]` |
| `chart list` | Array of objects |

## CSV Format

Standard CSV output, best for spreadsheet applications and data exchange.

### Example

```bash
gsheet -o csv range get "Sheet1!A1:C3"
```

Output:

```csv
Name,Age,Email
Alice,30,alice@x.co
Bob,25,bob@x.co
```

### Redirect to File

```bash
gsheet -o csv range get "Data!A:Z" > export.csv
```

### Import to Other Tools

```bash
# Import to pandas
gsheet -o csv range get "A1:D100" | python -c "
import pandas as pd
import sys
df = pd.read_csv(sys.stdin)
print(df.describe())
"

# Import to SQLite
gsheet -o csv range get "A1:D100" | sqlite3 :memory: '.import /dev/stdin data' '.schema'
```

### CSV Formatting

- RFC 4180 compliant
- Comma delimiter
- Quoted strings when necessary
- UTF-8 encoding

## Command-Specific Output

### sheet list

**Table:**
```
+----+---------+-------+---------+------+---------+
| ID | Title   | Index | Type    | Rows | Columns |
+----+---------+-------+---------+------+---------+
| 0  | Sheet1  | 0     | GRID    | 1000 | 26      |
+----+---------+-------+---------+------+---------+
```

**JSON:**
```json
[
  {
    "id": 0,
    "title": "Sheet1",
    "index": 0,
    "sheet_type": "GRID",
    "row_count": 1000,
    "column_count": 26
  }
]
```

### chart list

**Table:**
```
+----+-------------+--------+-----------+
| ID | Title       | Type   | Position  |
+----+-------------+--------+-----------+
| 1  | Sales Chart | COLUMN | Sheet1!A1 |
+----+-------------+--------+-----------+
```

**JSON:**
```json
[
  {
    "chart_id": 1,
    "title": "Sales Chart",
    "chart_type": "COLUMN",
    "position": "Sheet1!A1"
  }
]
```

## Combining with Shell Tools

### Table to Markdown

```bash
gsheet -o table range get "A1:D10" | sed 's/+/|/g; s/-/-/g'
```

### JSON to YAML

```bash
gsheet -o json range get "A1:D10" | python -c "
import json, yaml, sys
print(yaml.dump(json.load(sys.stdin)))
"
```

### CSV Statistics

```bash
gsheet -o csv range get "Data!A:B" | awk -F',' 'NR>1 {sum+=$2} END {print "Total:", sum}'
```

## Best Practices

| Use Case | Format |
|----------|--------|
| Interactive viewing | table |
| Scripting/automation | json |
| Data export | csv |
| Spreadsheet import | csv |
| API integration | json |
| Logging | json |

## See Also

- [Configuration Reference](configuration.md)
- [range command](../commands/range.md)
