# cell

Single cell operations.

## Commands

### cell get

Get a cell value.

```bash
gsheet cell get <CELL>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `CELL` | Cell reference in A1 notation (e.g., "A1", "Sheet1!B2") |

**Examples:**

```bash
# Get cell from default sheet
gsheet -s ID cell get "A1"

# Get cell from specific sheet
gsheet -s ID cell get "Sheet2!B5"

# Output as JSON
gsheet -s ID -o json cell get "A1"
```

### cell set

Set a cell value.

```bash
gsheet cell set <CELL> <VALUE>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `CELL` | Cell reference |
| `VALUE` | Value to set |

**Examples:**

```bash
# Set text value
gsheet -s ID cell set "A1" "Hello, World!"

# Set number
gsheet -s ID cell set "B2" "42.5"

# Set formula
gsheet -s ID cell set "C3" "=SUM(A1:A10)"

# Set in specific sheet
gsheet -s ID cell set "Data!A1" "Header"
```

### cell clear

Clear a cell.

```bash
gsheet cell clear <CELL>
```

### cell append

Append a row to a sheet.

```bash
gsheet cell append <SHEET> <VALUES>...
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `SHEET` | Sheet name |
| `VALUES` | Values to append (space-separated) |

**Examples:**

```bash
# Append a row
gsheet -s ID cell append "Sheet1" "John" "Doe" "john@example.com"

# Append with numbers
gsheet -s ID cell append "Data" "Product A" "29.99" "100"
```

## A1 Notation

Cell references use A1 notation:

| Example | Description |
|---------|-------------|
| `A1` | Cell A1 in the first sheet |
| `Sheet1!A1` | Cell A1 in "Sheet1" |
| `'Sheet Name'!A1` | Cell in sheet with spaces |

See [A1 Notation Reference](../reference/a1-notation.md) for details.

## See Also

- [range](range.md) - Operations on multiple cells
- [A1 Notation](../reference/a1-notation.md) - Range notation guide
