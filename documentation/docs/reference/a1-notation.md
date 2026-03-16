# A1 Notation Reference

A1 notation is the standard way to reference cells and ranges in Google Sheets.

## Basic Syntax

```
[SheetName!]ColumnRow[:ColumnRow]
```

## Cell References

### Single Cell

| Notation | Description |
|----------|-------------|
| `A1` | Cell A1 |
| `B5` | Cell B5 |
| `Z100` | Cell Z100 |
| `AA1` | Cell AA1 (column 27) |
| `AZ50` | Cell AZ50 (column 52) |

### Column Letters

| Column | Letter |
|--------|--------|
| 1 | A |
| 26 | Z |
| 27 | AA |
| 52 | AZ |
| 53 | BA |
| 702 | ZZ |
| 703 | AAA |

## Range References

### Cell Range

| Notation | Description |
|----------|-------------|
| `A1:B5` | Cells A1 through B5 |
| `A1:D10` | Cells A1 through D10 |
| `A1:Z1` | First row, columns A-Z |

### Column Range

| Notation | Description |
|----------|-------------|
| `A:A` | Entire column A |
| `A:D` | Columns A through D |
| `A:Z` | Columns A through Z |

### Row Range

| Notation | Description |
|----------|-------------|
| `1:1` | Entire row 1 |
| `1:10` | Rows 1 through 10 |
| `5:100` | Rows 5 through 100 |

### Open-ended Ranges

| Notation | Description |
|----------|-------------|
| `A1:A` | A1 to end of column A |
| `A1:1` | A1 to end of row 1 |
| `A5:D` | A5 to end of columns A-D |

## Sheet-Qualified References

### Basic

| Notation | Description |
|----------|-------------|
| `Sheet1!A1` | Cell A1 in Sheet1 |
| `Sheet1!A1:D10` | Range in Sheet1 |
| `Data!A:Z` | All of columns A-Z in Data sheet |

### Sheet Names with Spaces

Use single quotes for sheet names containing spaces or special characters:

| Notation | Description |
|----------|-------------|
| `'My Sheet'!A1` | Cell A1 in "My Sheet" |
| `'Q1 2024'!A1:D10` | Range in "Q1 2024" |
| `'Sheet-1'!A:Z` | Sheet name with hyphen |

### Special Characters

Sheet names requiring quotes:

- Spaces: `'My Sheet'`
- Hyphens: `'Sheet-1'`
- Numbers at start: `'2024 Data'`
- Special chars: `'Sales (Q1)'`

## Named Ranges

If you've defined named ranges in Google Sheets:

```bash
# Use the named range directly
gsheet -s ID range get "SalesData"

# Named range in specific sheet
gsheet -s ID range get "Sheet1!SalesData"
```

## Examples in gsheet-cli

### Reading Data

```bash
# Single cell
gsheet -s ID cell get "A1"
gsheet -s ID cell get "Sheet2!B5"
gsheet -s ID cell get "'Q1 Data'!C10"

# Ranges
gsheet -s ID range get "A1:D10"
gsheet -s ID range get "Sheet1!A:Z"
gsheet -s ID range get "'Monthly Report'!A1:F100"
```

### Writing Data

```bash
# Single cell
gsheet -s ID cell set "A1" "Hello"
gsheet -s ID cell set "Data!B2" "World"

# Ranges
gsheet -s ID range set "A1:B2" --json '[["a","b"],["c","d"]]'
```

### Formatting

```bash
# Format single cell
gsheet -s ID format bold "A1"

# Format range
gsheet -s ID format color "A1:Z1" --bg "#4285F4"

# Format entire column
gsheet -s ID format number "B:B" --pattern "#,##0.00"

# Format with sheet name
gsheet -s ID format bold "Sheet2!A1:D1"
```

## Common Patterns

### Header Row

```bash
# Format the first row as header
gsheet -s ID format bold "1:1"
gsheet -s ID format color "1:1" --bg "#E8E8E8"
```

### Data Column

```bash
# Format currency column
gsheet -s ID format number "C2:C1000" --pattern "$#,##0.00"
```

### Entire Sheet

```bash
# Read all data from a sheet
gsheet -s ID range get "Sheet1!A:Z"

# Clear entire sheet
gsheet -s ID sheet clear "Sheet1"
```

### Multiple Sheets

```bash
# Read from different sheets
gsheet -s ID range get "January!A1:D100"
gsheet -s ID range get "February!A1:D100"
gsheet -s ID range get "March!A1:D100"
```

## Escaping in Shell

When using special characters in shell:

```bash
# Single quotes in sheet name
gsheet -s ID range get "'My Sheet'!A1:D10"

# With bash variables
sheet="Q1 Data"
gsheet -s ID range get "'${sheet}'!A1:D10"
```

## Limitations

| Limit | Value |
|-------|-------|
| Max columns | 18,278 (ZZZ) |
| Max rows | 10,000,000 |
| Max cells | 10,000,000 |
| Sheet name length | 100 characters |

## See Also

- [cell command](../commands/cell.md)
- [range command](../commands/range.md)
- [Google Sheets A1 Notation](https://developers.google.com/sheets/api/guides/concepts#a1_notation)
