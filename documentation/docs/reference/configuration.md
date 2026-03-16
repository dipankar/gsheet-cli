# Configuration Reference

Complete reference for gsheet-cli configuration options.

## Configuration File Location

| Platform | Path |
|----------|------|
| Linux | `~/.config/gsheet-cli/config.toml` |
| macOS | `~/.config/gsheet-cli/config.toml` |
| Windows | `%APPDATA%\gsheet-cli\config.toml` |

Override with `--config` flag or `GSHEET_CONFIG` environment variable.

## Full Configuration Example

```toml
# gsheet-cli configuration file

#
# Authentication
#
[auth]
# Authentication method: "oauth" or "service_account"
method = "oauth"

# Path to OAuth client secret JSON
oauth_client_secret_path = "~/.config/gsheet-cli/client_secret.json"

# Path to service account key JSON
service_account_key_path = ""

# Directory for OAuth token cache
token_cache_path = "~/.config/gsheet-cli/tokens"

#
# Caching
#
[cache]
# Enable/disable local caching
enabled = true

# Path to DuckDB cache database
db_path = "~/.config/gsheet-cli/cache.db"

# Cache time-to-live in seconds (0 = no expiration)
ttl_seconds = 300

# Automatically sync cache on startup
auto_sync = true

# Maximum number of spreadsheets to cache
max_cached_spreadsheets = 100

#
# Output
#
[output]
# Default output format: "table", "json", or "csv"
format = "table"

# Color output: "auto", "always", or "never"
color = "auto"

# Show table headers
show_headers = true

#
# Spreadsheet Profiles
#
[spreadsheets.mysheet]
id = "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"
description = "My main spreadsheet"

[spreadsheets.work]
id = "1ABC...XYZ"
description = "Work spreadsheet"
```

## Authentication Section

### [auth]

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `method` | string | `"oauth"` | Authentication method |
| `oauth_client_secret_path` | string | `""` | Path to OAuth credentials |
| `service_account_key_path` | string | `""` | Path to service account key |
| `token_cache_path` | string | `"~/.config/gsheet-cli/tokens"` | OAuth token storage |

#### Authentication Methods

| Value | Description |
|-------|-------------|
| `oauth` | Interactive OAuth 2.0 (default) |
| `service_account` | Non-interactive service account |

## Cache Section

### [cache]

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `enabled` | boolean | `true` | Enable caching |
| `db_path` | string | `"~/.config/gsheet-cli/cache.db"` | Database path |
| `ttl_seconds` | integer | `300` | Cache TTL (0 = no expiration) |
| `auto_sync` | boolean | `true` | Sync on startup |
| `max_cached_spreadsheets` | integer | `100` | Max cached spreadsheets |

#### Recommended TTL Values

| Use Case | TTL (seconds) |
|----------|---------------|
| Real-time data | 30-60 |
| Frequently updated | 300 |
| Daily reports | 3600 |
| Reference data | 86400 |

## Output Section

### [output]

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `format` | string | `"table"` | Default output format |
| `color` | string | `"auto"` | Color mode |
| `show_headers` | boolean | `true` | Show table headers |

#### Output Formats

| Value | Description |
|-------|-------------|
| `table` | Human-readable table |
| `json` | JSON format |
| `csv` | CSV format |

#### Color Modes

| Value | Description |
|-------|-------------|
| `auto` | Color if terminal supports it |
| `always` | Always use color |
| `never` | Never use color |

## Profiles Section

### [spreadsheets.<name>]

Define named profiles for quick access:

```toml
[spreadsheets.myprofile]
id = "spreadsheet-id-here"
description = "Optional description"
```

| Key | Type | Required | Description |
|-----|------|----------|-------------|
| `id` | string | Yes | Spreadsheet ID |
| `description` | string | No | Human-readable description |

## Environment Variables

| Variable | Overrides | Description |
|----------|-----------|-------------|
| `GSHEET_CONFIG` | `--config` | Config file path |
| `GSHEET_SPREADSHEET` | `--spreadsheet` | Default spreadsheet ID |
| `GSHEET_PROFILE` | `--profile` | Default profile name |
| `GSHEET_OUTPUT` | `--output` | Default output format |

### Example

```bash
export GSHEET_CONFIG=/etc/gsheet-cli/config.toml
export GSHEET_PROFILE=production
export GSHEET_OUTPUT=json
```

## Command Line Precedence

Options are resolved in this order (highest to lowest):

1. Command line flags (`--spreadsheet`, `--profile`, etc.)
2. Environment variables (`GSHEET_*`)
3. Configuration file values
4. Built-in defaults

## Modifying Configuration

### Using config command

```bash
# Set a value
gsheet config set cache.ttl_seconds 600

# View configuration
gsheet config show
```

### Direct file editing

Edit `~/.config/gsheet-cli/config.toml` directly with any text editor.

## See Also

- [config command](../commands/config.md)
- [Working with Profiles](../guides/profiles.md)
- [Caching Guide](../guides/caching.md)
