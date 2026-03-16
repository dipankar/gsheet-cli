# range

Range operations for working with multiple cells.

## Commands

### range get

Get values from a range.

```bash
gsheet range get <RANGE>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `RANGE` | Range in A1 notation (e.g., "A1:D10", "Sheet1!A1:C5") |

**Examples:**

```bash
# Get range from default sheet
gsheet -s ID range get "A1:D10"

# Get from specific sheet
gsheet -s ID range get "Data!A1:Z100"

# Get entire column
gsheet -s ID range get "A:A"

# Get entire row
gsheet -s ID range get "1:1"

# Output as JSON
gsheet -s ID -o json range get "A1:B5"

# Output as CSV
gsheet -s ID -o csv range get "A1:Z100" > data.csv
```

### range set

Set values in a range.

```bash
gsheet range set <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--file <PATH>` | CSV file with values |
| `--json <JSON>` | JSON array of values (2D array) |

**Examples:**

```bash
# Set from JSON
gsheet -s ID range set "A1:B2" --json '[["Name","Age"],["Alice",30]]'

# Set from CSV file
gsheet -s ID range set "A1" --file data.csv

# Set formulas
gsheet -s ID range set "C1:C3" --json '[["=A1+B1"],["=A2+B2"],["=A3+B3"]]'
```

### range clear

Clear a range.

```bash
gsheet range clear <RANGE>
```

**Examples:**

```bash
# Clear specific range
gsheet -s ID range clear "A1:D10"

# Clear entire sheet data
gsheet -s ID range clear "Sheet1!A:Z"
```

### range find

Find cells matching a regex pattern.

```bash
gsheet range find <RANGE> --pattern <REGEX>
```

**Options:**

| Option | Description |
|--------|-------------|
| `--pattern <REGEX>` | Regular expression to match |

**Examples:**

```bash
# Find cells containing "error"
gsheet -s ID range find "A1:Z100" --pattern "error"

# Find cells with email addresses
gsheet -s ID range find "A:A" --pattern "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}"

# Find TODO or FIXME
gsheet -s ID range find "A1:Z1000" --pattern "TODO|FIXME"
```

## Input Formats

### JSON Format

Values must be a 2D array:

```json
[
  ["Header1", "Header2", "Header3"],
  ["Row1Col1", "Row1Col2", "Row1Col3"],
  ["Row2Col1", "Row2Col2", "Row2Col3"]
]
```

### CSV Format

Standard CSV with comma delimiter:

```csv
Name,Age,Email
Alice,30,alice@example.com
Bob,25,bob@example.com
```

## A1 Notation Examples

| Notation | Description |
|----------|-------------|
| `A1:D10` | Cells A1 to D10 |
| `A:A` | Entire column A |
| `1:1` | Entire row 1 |
| `A1:D` | A1 to end of column D |
| `Sheet1!A1:B5` | Range in specific sheet |
| `'My Sheet'!A1:B5` | Sheet name with spaces |

## See Also

- [cell](cell.md) - Single cell operations
- [format](format.md) - Format ranges
- [A1 Notation](../reference/a1-notation.md) - Complete notation guide
