# Automation & Scripting

gsheet-cli is designed for automation. This guide covers shell scripting, CI/CD integration, and advanced automation patterns.

## Shell Scripting Basics

### Simple Script

```bash
#!/bin/bash
# export-data.sh

PROFILE="sales"
OUTPUT_DIR="./exports"

mkdir -p "$OUTPUT_DIR"

# Export each sheet
for sheet in "Q1" "Q2" "Q3" "Q4"; do
  gsheet -p "$PROFILE" -o csv range get "${sheet}!A:Z" > "$OUTPUT_DIR/${sheet}.csv"
  echo "Exported $sheet"
done
```

### Error Handling

```bash
#!/bin/bash
set -e  # Exit on error

PROFILE="mydata"

# Function to handle errors
error_exit() {
  echo "Error: $1" >&2
  exit 1
}

# Check authentication
gsheet auth status > /dev/null 2>&1 || error_exit "Not authenticated"

# Read data with error checking
if ! data=$(gsheet -p "$PROFILE" -o json range get "Sheet1!A1:D100"); then
  error_exit "Failed to read data"
fi

echo "$data" | jq '.[] | select(.status == "active")'
```

### Using JSON Output

```bash
#!/bin/bash
# process-data.sh

# Get data as JSON
data=$(gsheet -p mysheet -o json range get "Data!A1:E100")

# Process with jq
echo "$data" | jq -r '.[] | [.[0], .[1]] | @csv'

# Count rows
row_count=$(echo "$data" | jq 'length')
echo "Total rows: $row_count"

# Filter data
echo "$data" | jq '.[] | select(.[2] > 100)'
```

## Batch Operations

### Update Multiple Cells

```bash
#!/bin/bash
# update-prices.sh

PROFILE="inventory"

# Read product IDs
products=$(gsheet -p "$PROFILE" -o json range get "Products!A2:A100" | jq -r '.[] | .[0]')

for product in $products; do
  # Get new price from API
  new_price=$(curl -s "https://api.example.com/price/$product" | jq -r '.price')

  # Update spreadsheet
  gsheet -p "$PROFILE" cell set "Products!B${product}" "$new_price"
done
```

### Sync Multiple Spreadsheets

```bash
#!/bin/bash
# sync-all.sh

profiles=("sales-east" "sales-west" "sales-central")

for profile in "${profiles[@]}"; do
  echo "Syncing $profile..."

  # Pull latest data
  gsheet -p "$profile" cache pull

  # Export to backup
  gsheet -p "$profile" -o csv range get "Data!A:Z" > "backup/${profile}.csv"

  echo "Done with $profile"
done
```

## CI/CD Integration

### GitHub Actions

```yaml
# .github/workflows/sheets-report.yml
name: Generate Report

on:
  schedule:
    - cron: '0 9 * * *'  # Daily at 9 AM

jobs:
  report:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v4

      - name: Install gsheet-cli
        run: |
          cargo install --path .

      - name: Configure auth
        run: |
          mkdir -p ~/.config/gsheet-cli
          echo '${{ secrets.GSHEET_SERVICE_ACCOUNT }}' > ~/.config/gsheet-cli/service-account.json

      - name: Login
        run: |
          gsheet auth login --service-account ~/.config/gsheet-cli/service-account.json

      - name: Generate report
        run: |
          ./scripts/generate-report.sh

      - name: Upload to sheet
        run: |
          gsheet -s ${{ secrets.REPORT_SHEET_ID }} range set "Report!A1" --file report.csv
```

### GitLab CI

```yaml
# .gitlab-ci.yml
stages:
  - sync

sync-sheets:
  stage: sync
  image: rust:latest
  script:
    - cargo install --path .
    - echo "$SERVICE_ACCOUNT_KEY" > /tmp/sa.json
    - gsheet auth login --service-account /tmp/sa.json
    - gsheet -s $SHEET_ID cache sync
  only:
    - main
```

### Jenkins Pipeline

```groovy
pipeline {
    agent any

    environment {
        SHEET_ID = credentials('google-sheet-id')
        SA_KEY = credentials('google-service-account')
    }

    stages {
        stage('Sync Data') {
            steps {
                sh '''
                    gsheet auth login --service-account $SA_KEY
                    gsheet -s $SHEET_ID cache pull
                    gsheet -s $SHEET_ID -o csv range get "Data!A:Z" > data.csv
                '''
            }
        }

        stage('Process') {
            steps {
                sh './process-data.sh'
            }
        }

        stage('Upload') {
            steps {
                sh 'gsheet -s $SHEET_ID range set "Results!A1" --file results.csv'
            }
        }
    }
}
```

## Cron Jobs

### Daily Export

```bash
# /etc/cron.d/gsheet-export
# Export sales data every day at midnight

0 0 * * * user /usr/local/bin/gsheet -p sales -o csv range get "Daily!A:Z" > /data/sales-$(date +\%Y\%m\%d).csv
```

### Hourly Sync

```bash
# Sync every hour
0 * * * * user /usr/local/bin/gsheet -p metrics cache sync >> /var/log/gsheet-sync.log 2>&1
```

## Advanced Patterns

### Retry Logic

```bash
#!/bin/bash
# retry.sh

retry() {
  local max_attempts=3
  local delay=5
  local attempt=1

  while [ $attempt -le $max_attempts ]; do
    if "$@"; then
      return 0
    fi

    echo "Attempt $attempt failed. Retrying in ${delay}s..."
    sleep $delay
    attempt=$((attempt + 1))
    delay=$((delay * 2))
  done

  return 1
}

# Use with gsheet commands
retry gsheet -p mysheet cache sync
```

### Parallel Operations

```bash
#!/bin/bash
# parallel-export.sh

export_sheet() {
  local sheet="$1"
  gsheet -p mydata -o csv range get "${sheet}!A:Z" > "exports/${sheet}.csv"
}

export -f export_sheet

# Export sheets in parallel
sheets=("Sheet1" "Sheet2" "Sheet3" "Sheet4")
printf '%s\n' "${sheets[@]}" | xargs -P 4 -I {} bash -c 'export_sheet "$@"' _ {}
```

### Conditional Updates

```bash
#!/bin/bash
# conditional-update.sh

PROFILE="inventory"

# Get current stock
current=$(gsheet -p "$PROFILE" -o json cell get "Stock!B2" | jq -r '.[0][0]')

# Calculate new value
new_stock=$((current - 10))

# Only update if stock is low
if [ "$new_stock" -lt 100 ]; then
  gsheet -p "$PROFILE" cell set "Stock!C2" "LOW"
  # Send alert
  curl -X POST "https://hooks.slack.com/..." \
    -d '{"text": "Stock low: '"$new_stock"' units"}'
fi
```

## Environment Variables

```bash
# Set defaults for automation
export GSHEET_CONFIG="/etc/gsheet-cli/config.toml"
export GSHEET_PROFILE="production"
export GSHEET_OUTPUT="json"

# Now commands use these defaults
gsheet range get "A1:D10"
```

## Logging

```bash
#!/bin/bash
# with-logging.sh

LOG_FILE="/var/log/gsheet-$(date +%Y%m%d).log"

log() {
  echo "[$(date '+%Y-%m-%d %H:%M:%S')] $1" >> "$LOG_FILE"
}

log "Starting sync"

if gsheet -p mysheet cache sync >> "$LOG_FILE" 2>&1; then
  log "Sync completed successfully"
else
  log "ERROR: Sync failed"
  exit 1
fi
```

## Best Practices

1. **Use service accounts** for automation (not OAuth)
2. **Store credentials securely** (secrets managers, encrypted storage)
3. **Add error handling** to all scripts
4. **Log operations** for debugging
5. **Use profiles** for environment separation
6. **Test in staging** before production
7. **Add retry logic** for network operations
8. **Monitor script execution** with alerts

## See Also

- [script command](../commands/script.md) - Apps Script automation
- [cache command](../commands/cache.md) - Cache management
- [MCP Server](mcp-server.md) - AI integration
