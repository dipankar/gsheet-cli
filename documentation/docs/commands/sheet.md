# sheet

Sheet/tab operations within a spreadsheet.

## Commands

### sheet list

List all sheets in the spreadsheet.

```bash
gsheet sheet list
```

### sheet create

Create a new sheet.

```bash
gsheet sheet create <NAME> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `NAME` | Name for the new sheet |

**Options:**

| Option | Description |
|--------|-------------|
| `--index <INDEX>` | Insert at specific position (0-based) |

**Examples:**

```bash
# Create a sheet at the end
gsheet -s ID sheet create "New Sheet"

# Create at specific position
gsheet -s ID sheet create "First Sheet" --index 0
```

### sheet delete

Delete a sheet.

```bash
gsheet sheet delete <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### sheet rename

Rename a sheet.

```bash
gsheet sheet rename <OLD_NAME> <NEW_NAME>
```

### sheet info

Show detailed information about a sheet.

```bash
gsheet sheet info [NAME]
```

If no name is provided, shows info for the first sheet.

### sheet duplicate

Duplicate a sheet.

```bash
gsheet sheet duplicate <SOURCE> <NEW_NAME>
```

### sheet freeze

Freeze rows and/or columns.

```bash
gsheet sheet freeze --sheet <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--rows <COUNT>` | Number of rows to freeze from top |
| `--columns <COUNT>` | Number of columns to freeze from left |

**Examples:**

```bash
# Freeze header row
gsheet -s ID sheet freeze --sheet "Data" --rows 1

# Freeze first column
gsheet -s ID sheet freeze --sheet "Data" --columns 1

# Freeze both
gsheet -s ID sheet freeze --sheet "Data" --rows 1 --columns 2
```

### sheet unfreeze

Unfreeze all rows and columns.

```bash
gsheet sheet unfreeze --sheet <NAME>
```

### sheet column-width

Set column width in pixels.

```bash
gsheet sheet column-width --sheet <NAME> <COLUMN> --width <PIXELS>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `COLUMN` | Column letter or range (e.g., "A" or "A:C") |

**Examples:**

```bash
# Set single column width
gsheet -s ID sheet column-width --sheet "Data" A --width 200

# Set range of columns
gsheet -s ID sheet column-width --sheet "Data" A:D --width 150
```

### sheet row-height

Set row height in pixels.

```bash
gsheet sheet row-height --sheet <NAME> <ROW> --height <PIXELS>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `ROW` | Row number or range (e.g., "1" or "1:5") |

### sheet auto-resize

Auto-resize columns or rows to fit content.

```bash
gsheet sheet auto-resize --sheet <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--columns <RANGE>` | Column range (e.g., "A:D") or "all" |
| `--rows <RANGE>` | Row range (e.g., "1:10") or "all" |

**Examples:**

```bash
# Auto-resize all columns
gsheet -s ID sheet auto-resize --sheet "Data" --columns all

# Auto-resize specific columns
gsheet -s ID sheet auto-resize --sheet "Data" --columns A:F
```

### sheet hide

Hide rows or columns.

```bash
gsheet sheet hide --sheet <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--rows <RANGE>` | Row range to hide (e.g., "2:5") |
| `--columns <RANGE>` | Column range to hide (e.g., "B:D") |

### sheet show

Unhide rows or columns.

```bash
gsheet sheet show --sheet <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--rows <RANGE>` | Row range to show |
| `--columns <RANGE>` | Column range to show |

### sheet clear

Clear sheet contents.

```bash
gsheet sheet clear <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--format-only` | Clear formatting only, keep values |
| `--values-only` | Clear values only, keep formatting |

### sheet tab-color

Set sheet tab color.

```bash
gsheet sheet tab-color <NAME> --color <HEX>
```

**Example:**

```bash
gsheet -s ID sheet tab-color "Important" --color "#FF0000"
```

### sheet protect

Protect a sheet from editing.

```bash
gsheet sheet protect <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--description <TEXT>` | Protection description |
| `--warning-only` | Allow edits but show warning |

### sheet resize

Change sheet dimensions.

```bash
gsheet sheet resize <NAME> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--rows <COUNT>` | Number of rows |
| `--columns <COUNT>` | Number of columns |

## Examples

### Complete Workflow

```bash
# Create a new data sheet
gsheet -s ID sheet create "Q1 Data"

# Set tab color
gsheet -s ID sheet tab-color "Q1 Data" --color "#34A853"

# Freeze header row
gsheet -s ID sheet freeze --sheet "Q1 Data" --rows 1

# Auto-resize columns after adding data
gsheet -s ID sheet auto-resize --sheet "Q1 Data" --columns all

# Protect the sheet
gsheet -s ID sheet protect "Q1 Data" --description "Q1 finalized data"
```

## See Also

- [format](format.md) - Cell formatting
- [range](range.md) - Range operations
