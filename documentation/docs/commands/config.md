# config

Configuration management commands.

## Commands

### config show

Display current configuration.

```bash
gsheet config show
```

**Example output:**

```toml
[auth]
method = "oauth"
token_cache_path = "/home/user/.config/gsheet-cli/tokens"

[cache]
enabled = true
ttl_seconds = 300
auto_sync = true

[output]
format = "table"
color = "auto"

[spreadsheets.mysheet]
id = "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
description = "My main spreadsheet"
```

### config set

Set a configuration value.

```bash
gsheet config set <KEY> <VALUE>
```

**Common Keys:**

| Key | Values | Description |
|-----|--------|-------------|
| `auth.method` | oauth, service_account | Authentication method |
| `cache.enabled` | true, false | Enable/disable caching |
| `cache.ttl_seconds` | number | Cache TTL in seconds |
| `cache.auto_sync` | true, false | Auto-sync on startup |
| `output.format` | table, json, csv | Default output format |
| `output.color` | auto, always, never | Color output |

**Examples:**

```bash
# Set default output format
gsheet config set output.format json

# Disable caching
gsheet config set cache.enabled false

# Set cache TTL to 10 minutes
gsheet config set cache.ttl_seconds 600
```

## Profile Management

### config profile add

Add a new spreadsheet profile.

```bash
gsheet config profile add <NAME> --spreadsheet <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--spreadsheet <ID>` | Spreadsheet ID (required) |
| `--description <TEXT>` | Human-readable description |

**Examples:**

```bash
# Add a profile
gsheet config profile add mydata --spreadsheet "1ABC...XYZ" --description "Main data sheet"

# Use the profile
gsheet -p mydata sheet list
```

### config profile remove

Remove a profile.

```bash
gsheet config profile remove <NAME>
```

### config profile list

List all profiles.

```bash
gsheet config profile list
```

**Example output:**

```
+----------+------------------------------------------+---------------------+
| Name     | Spreadsheet ID                           | Description         |
+----------+------------------------------------------+---------------------+
| mydata   | 1ABC...XYZ                               | Main data sheet     |
| reports  | 1DEF...UVW                               | Monthly reports     |
| backup   | 1GHI...RST                               | Data backup         |
+----------+------------------------------------------+---------------------+
```

## Configuration File

Configuration is stored in TOML format at:

- **Linux/macOS**: `~/.config/gsheet-cli/config.toml`
- **Windows**: `%APPDATA%\gsheet-cli\config.toml`

### Full Configuration Example

```toml
# Authentication settings
[auth]
method = "oauth"
oauth_client_secret_path = "~/.config/gsheet-cli/client_secret.json"
service_account_key_path = ""
token_cache_path = "~/.config/gsheet-cli/tokens"

# Cache settings
[cache]
enabled = true
db_path = "~/.config/gsheet-cli/cache.db"
ttl_seconds = 300
auto_sync = true
max_cached_spreadsheets = 100

# Output settings
[output]
format = "table"
color = "auto"
show_headers = true

# Spreadsheet profiles
[spreadsheets.work]
id = "1ABC...XYZ"
description = "Work spreadsheet"

[spreadsheets.personal]
id = "1DEF...UVW"
description = "Personal data"
```

## Environment Variables

Override configuration with environment variables:

| Variable | Description |
|----------|-------------|
| `GSHEET_CONFIG` | Custom config file path |
| `GSHEET_SPREADSHEET` | Default spreadsheet ID |
| `GSHEET_PROFILE` | Default profile |
| `GSHEET_OUTPUT` | Default output format |

**Examples:**

```bash
# Use custom config
GSHEET_CONFIG=/path/to/config.toml gsheet sheet list

# Set default spreadsheet
export GSHEET_SPREADSHEET="1ABC...XYZ"
gsheet sheet list  # Uses exported ID
```

## See Also

- [Configuration Reference](../reference/configuration.md) - Complete reference
- [Working with Profiles](../guides/profiles.md) - Profile guide
- [Authentication](../getting-started/authentication.md)
