# pivot

Pivot table operations.

## Commands

### pivot list

List all pivot tables in the spreadsheet.

```bash
gsheet pivot list
```

### pivot get

Get details of a specific pivot table.

```bash
gsheet pivot get <LOCATION>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `LOCATION` | Pivot table location (e.g., "PivotSheet!A1") |

### pivot create

Create a new pivot table.

```bash
gsheet pivot create --source <RANGE> --anchor <LOCATION> --values <SPEC> [OPTIONS]
```

**Required Options:**

| Option | Description |
|--------|-------------|
| `--source <RANGE>` | Source data range (e.g., "Data!A1:E1000") |
| `--anchor <LOCATION>` | Anchor cell for pivot table |
| `--values <SPEC>` | Value specifications |

**Optional:**

| Option | Description |
|--------|-------------|
| `--rows <SPEC>` | Row grouping column offsets |
| `--columns <SPEC>` | Column grouping column offsets |
| `--filters <SPEC>` | Filter specifications |
| `--from-json <PATH>` | Load config from JSON |

**Value Specification Format:**

```
column_offset:FUNCTION,column_offset:FUNCTION
```

**Functions:**

| Function | Description |
|----------|-------------|
| `SUM` | Sum of values |
| `COUNT` | Count of values |
| `AVERAGE` | Average value |
| `MAX` | Maximum value |
| `MIN` | Minimum value |
| `MEDIAN` | Median value |
| `STDEV` | Standard deviation |

**Examples:**

```bash
# Basic pivot table
gsheet -s ID pivot create \
  --source "Data!A1:E1000" \
  --anchor "Pivot!A1" \
  --rows "0" \
  --values "2:SUM"

# Pivot with multiple aggregations
gsheet -s ID pivot create \
  --source "Sales!A1:F5000" \
  --anchor "Analysis!A1" \
  --rows "0,1" \
  --columns "2" \
  --values "3:SUM,4:AVERAGE"

# Pivot with filters
gsheet -s ID pivot create \
  --source "Data!A1:E1000" \
  --anchor "Pivot!A1" \
  --rows "0" \
  --values "2:SUM" \
  --filters "4:Active,Pending"
```

### pivot update

Update a pivot table.

```bash
gsheet pivot update <LOCATION> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--rows <SPEC>` | New row grouping |
| `--columns <SPEC>` | New column grouping |
| `--values <SPEC>` | New value specifications |
| `--from-json <PATH>` | Load updates from JSON |

### pivot delete

Delete a pivot table.

```bash
gsheet pivot delete <LOCATION>
```

### pivot refresh

Refresh a pivot table's data.

```bash
gsheet pivot refresh <LOCATION>
```

## Specification Formats

### Row/Column Specifications

Column offsets are 0-based indices from the source data:

```bash
# Single column
--rows "0"

# Multiple columns (nested grouping)
--rows "0,1,2"
```

### Value Specifications

Format: `column:FUNCTION,column:FUNCTION`

```bash
# Single aggregation
--values "3:SUM"

# Multiple aggregations
--values "3:SUM,4:AVERAGE,5:COUNT"
```

### Filter Specifications

Format: `column:value1,value2;column2:value3`

```bash
# Single filter
--filters "4:Active"

# Multiple values
--filters "4:Active,Pending"

# Multiple columns
--filters "4:Active;5:2024"
```

## Examples

### Sales Analysis Pivot

```bash
# Source data columns:
# 0: Region, 1: Product, 2: Date, 3: Revenue, 4: Units

# Create pivot: Region x Product with Revenue sum
gsheet -s ID pivot create \
  --source "Sales!A1:E10000" \
  --anchor "Analysis!A1" \
  --rows "0" \
  --columns "1" \
  --values "3:SUM"

# Refresh after data changes
gsheet -s ID pivot refresh "Analysis!A1"
```

### Employee Report Pivot

```bash
# Columns: Department, Role, Name, Salary, Status

# Pivot by Department and Role
gsheet -s ID pivot create \
  --source "Employees!A1:E500" \
  --anchor "Report!A1" \
  --rows "0,1" \
  --values "3:AVERAGE,3:COUNT" \
  --filters "4:Active"
```

## See Also

- [chart](chart.md) - Chart operations
- [range](range.md) - Data range operations
