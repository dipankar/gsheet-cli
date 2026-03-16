# format

Cell formatting commands.

## Commands

### format color

Set cell colors.

```bash
gsheet format color <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--bg <HEX>` | Background color (e.g., "#FF0000") |
| `--fg <HEX>` | Foreground/text color |

**Examples:**

```bash
# Set background color
gsheet -s ID format color "A1:Z1" --bg "#4285F4"

# Set text color
gsheet -s ID format color "A1:A10" --fg "#FF0000"

# Set both
gsheet -s ID format color "A1:D1" --bg "#34A853" --fg "#FFFFFF"
```

### format bold

Apply bold formatting.

```bash
gsheet format bold <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--off` | Remove bold formatting |

### format italic

Apply italic formatting.

```bash
gsheet format italic <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--off` | Remove italic formatting |

### format underline

Apply underline formatting.

```bash
gsheet format underline <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--off` | Remove underline formatting |

### format strikethrough

Apply strikethrough formatting.

```bash
gsheet format strikethrough <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--off` | Remove strikethrough formatting |

### format font

Set font properties.

```bash
gsheet format font <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--family <NAME>` | Font family (e.g., "Arial", "Roboto") |
| `--size <SIZE>` | Font size in points |

**Examples:**

```bash
# Set font family
gsheet -s ID format font "A1:Z1" --family "Roboto"

# Set font size
gsheet -s ID format font "A1:Z100" --size 12

# Set both
gsheet -s ID format font "A1:Z1" --family "Arial" --size 14
```

### format align

Set text alignment.

```bash
gsheet format align <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--horizontal <ALIGN>` | `left`, `center`, `right` |
| `--vertical <ALIGN>` | `top`, `middle`, `bottom` |

**Examples:**

```bash
# Center horizontally
gsheet -s ID format align "A1:D1" --horizontal center

# Align top
gsheet -s ID format align "A1:A10" --vertical top

# Center both ways
gsheet -s ID format align "B2:D5" --horizontal center --vertical middle
```

### format wrap

Set text wrapping.

```bash
gsheet format wrap <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--strategy <STRATEGY>` | `overflow`, `clip`, `wrap` (default: wrap) |

**Strategies:**

| Strategy | Description |
|----------|-------------|
| `overflow` | Text overflows into adjacent cells |
| `clip` | Text is clipped at cell boundary |
| `wrap` | Text wraps to multiple lines |

### format number

Set number format.

```bash
gsheet format number <RANGE> --pattern <PATTERN>
```

**Common Patterns:**

| Pattern | Example Output |
|---------|----------------|
| `#,##0` | 1,234 |
| `#,##0.00` | 1,234.56 |
| `0%` | 75% |
| `0.00%` | 75.50% |
| `$#,##0.00` | $1,234.56 |
| `yyyy-mm-dd` | 2024-01-15 |

### format border

Set cell borders.

```bash
gsheet format border <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--style <STYLE>` | Border style (default: solid) |
| `--color <HEX>` | Border color |
| `--all` | Apply to all borders (default) |
| `--outer` | Apply only to outer borders |
| `--top` | Apply to top border |
| `--bottom` | Apply to bottom border |
| `--left` | Apply to left border |
| `--right` | Apply to right border |

**Styles:**

| Style | Description |
|-------|-------------|
| `solid` | Thin solid line |
| `medium` | Medium solid line |
| `thick` | Thick solid line |
| `dashed` | Dashed line |
| `dotted` | Dotted line |
| `double` | Double line |
| `none` | Remove border |

**Examples:**

```bash
# Add solid borders
gsheet -s ID format border "A1:D10" --style solid

# Add thick outer border
gsheet -s ID format border "A1:D10" --style thick --outer

# Add colored border
gsheet -s ID format border "A1:D10" --style solid --color "#FF0000"

# Add border to specific sides
gsheet -s ID format border "A1:D1" --style medium --bottom
```

### format merge

Merge cells.

```bash
gsheet format merge <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--merge-type <TYPE>` | `all`, `rows`, `columns` (default: all) |

**Merge Types:**

| Type | Description |
|------|-------------|
| `all` | Merge all cells into one |
| `rows` | Merge cells in each row |
| `columns` | Merge cells in each column |

### format unmerge

Unmerge cells.

```bash
gsheet format unmerge <RANGE>
```

## Examples

### Style a Header Row

```bash
# Bold, colored header
gsheet -s ID format bold "1:1"
gsheet -s ID format color "1:1" --bg "#4285F4" --fg "#FFFFFF"
gsheet -s ID format align "1:1" --horizontal center
gsheet -s ID format border "1:1" --style medium --bottom
```

### Format a Data Table

```bash
# Format entire table
gsheet -s ID format border "A1:D10" --style solid
gsheet -s ID format align "B2:D10" --horizontal right
gsheet -s ID format number "C2:C10" --pattern "$#,##0.00"
```

## See Also

- [sheet](sheet.md) - Sheet-level formatting (freeze, resize)
- [A1 Notation](../reference/a1-notation.md) - Range notation guide
