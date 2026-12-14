# chart

Chart creation and management.

## Commands

### chart list

List all charts in the spreadsheet.

```bash
gsheet chart list
```

### chart get

Get details of a specific chart.

```bash
gsheet chart get <ID>
```

### chart create

Create a new chart.

```bash
gsheet chart create --chart-type <TYPE> --data <RANGE> [OPTIONS]
```

**Required Options:**

| Option | Description |
|--------|-------------|
| `-t, --chart-type <TYPE>` | Chart type |
| `--data <RANGE>` | Data range in A1 notation |

**Optional:**

| Option | Description |
|--------|-------------|
| `--title <TEXT>` | Chart title |
| `--subtitle <TEXT>` | Chart subtitle |
| `--sheet <NAME>` | Sheet to place chart |
| `--legend <POSITION>` | Legend position |
| `--stacked` | Create stacked chart |
| `--3d` | Create 3D chart |
| `--background-color <HEX>` | Background color |
| `--from-json <PATH>` | Load config from JSON |

**Chart Types:**

| Type | Description |
|------|-------------|
| `line` | Line chart |
| `bar` | Horizontal bar chart |
| `column` | Vertical column chart |
| `pie` | Pie chart |
| `area` | Area chart |
| `scatter` | Scatter plot |
| `combo` | Combination chart |
| `bubble` | Bubble chart |
| `candlestick` | Candlestick chart |
| `histogram` | Histogram |
| `treemap` | Treemap |
| `scorecard` | Scorecard |
| `waterfall` | Waterfall chart |
| `org` | Organizational chart |

**Legend Positions:**

| Position | Description |
|----------|-------------|
| `bottom` | Below the chart |
| `top` | Above the chart |
| `left` | Left of the chart |
| `right` | Right of the chart |
| `none` | No legend |

**Examples:**

```bash
# Basic column chart
gsheet -s ID chart create --chart-type column --data "A1:B10" --title "Sales"

# Pie chart with legend
gsheet -s ID chart create --chart-type pie --data "A1:B5" --title "Distribution" --legend right

# Stacked bar chart
gsheet -s ID chart create --chart-type bar --data "A1:C10" --title "Quarterly" --stacked
```

### chart update

Update a chart.

```bash
gsheet chart update <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--title <TEXT>` | New chart title |
| `--from-json <PATH>` | Load updates from JSON |

### chart move

Move and resize a chart.

```bash
gsheet chart move <ID> --row <ROW> --col <COL> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--row <ROW>` | Target row (required) |
| `--col <COL>` | Target column (required) |
| `--width <PIXELS>` | Chart width |
| `--height <PIXELS>` | Chart height |
| `--sheet <NAME>` | Target sheet |

### chart delete

Delete a chart.

```bash
gsheet chart delete <ID>
```

## Specialized Chart Commands

### chart bubble

Create a bubble chart.

```bash
gsheet chart bubble --x-data <RANGE> --y-data <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--x-data <RANGE>` | X-axis data range (required) |
| `--y-data <RANGE>` | Y-axis data range (required) |
| `--sizes <RANGE>` | Bubble sizes data range |
| `--series <RANGE>` | Series/labels data range |
| `--title <TEXT>` | Chart title |
| `--sheet <NAME>` | Target sheet |

### chart candlestick

Create a candlestick (OHLC) chart.

```bash
gsheet chart candlestick --data <RANGE> [OPTIONS]
```

Data should contain: Open, High, Low, Close columns.

### chart scorecard

Create a scorecard chart.

```bash
gsheet chart scorecard --value <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--value <RANGE>` | Key value range (required) |
| `--baseline <RANGE>` | Baseline value range |
| `--title <TEXT>` | Chart title |

### chart histogram

Create a histogram.

```bash
gsheet chart histogram --data <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--data <RANGE>` | Data range (required) |
| `--bucket-size <SIZE>` | Bucket size |

### chart treemap

Create a treemap chart.

```bash
gsheet chart treemap --labels <RANGE> --sizes <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--labels <RANGE>` | Labels data range (required) |
| `--sizes <RANGE>` | Sizes data range (required) |
| `--parents <RANGE>` | Parent labels range |
| `--colors <RANGE>` | Colors data range |

### chart waterfall

Create a waterfall chart.

```bash
gsheet chart waterfall --data <RANGE> [OPTIONS]
```

### chart org

Create an organizational chart.

```bash
gsheet chart org --labels <RANGE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--labels <RANGE>` | Labels data range (required) |
| `--parents <RANGE>` | Parent labels range |
| `--tooltips <RANGE>` | Tooltips data range |

## Examples

### Sales Dashboard

```bash
# Create column chart for monthly sales
gsheet -s ID chart create --chart-type column \
  --data "Sales!A1:B12" \
  --title "Monthly Sales 2024" \
  --legend bottom

# Create pie chart for category breakdown
gsheet -s ID chart create --chart-type pie \
  --data "Categories!A1:B5" \
  --title "Sales by Category"
```

### Financial Chart

```bash
# Create candlestick chart
gsheet -s ID chart candlestick \
  --data "Stock!A1:E30" \
  --title "ACME Stock Price"
```

## See Also

- [pivot](pivot.md) - Pivot table operations
- [range](range.md) - Data range operations
