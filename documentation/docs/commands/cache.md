# cache

Local cache management commands.

gsheet-cli uses DuckDB for local caching, enabling faster operations and offline access.

## Commands

### cache status

Show cache status and statistics.

```bash
gsheet cache status
```

**Example output:**

```
Cache Status:
  Location: ~/.config/gsheet-cli/cache.db
  Size: 2.4 MB
  Spreadsheets cached: 3
  Total cells: 15,420
  Last sync: 2024-01-15 10:30:00 UTC
```

### cache sync

Synchronize cache with remote (push local changes, then pull).

```bash
gsheet cache sync [SPREADSHEET_ID]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `SPREADSHEET_ID` | Specific spreadsheet (optional, syncs current if omitted) |

### cache pull

Pull data from remote to cache.

```bash
gsheet cache pull [SPREADSHEET_ID]
```

### cache push

Push local changes to remote.

```bash
gsheet cache push [SPREADSHEET_ID]
```

### cache invalidate

Invalidate/clear cache for a spreadsheet.

```bash
gsheet cache invalidate [SPREADSHEET_ID]
```

If no ID is provided, invalidates all cached data.

### cache clear

Clear all cached data.

```bash
gsheet cache clear
```

## How Caching Works

### Data Flow

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│  gsheet     │ ──▶ │   DuckDB    │ ──▶ │  Google     │
│  commands   │     │   cache     │     │  Sheets API │
└─────────────┘     └─────────────┘     └─────────────┘
```

1. **Read operations**: Check cache first, fetch from API if stale
2. **Write operations**: Write to API, update cache
3. **Sync**: Bidirectional synchronization

### Cache TTL

Data is considered fresh for a configurable TTL (default: 300 seconds).

```bash
# Check TTL in config
gsheet config show

# Bypass cache for a single operation
gsheet --no-cache range get "A1:D10"
```

### Dirty Tracking

Local modifications are tracked with a "dirty" flag:

- Modified cells are marked dirty
- `cache push` sends dirty cells to API
- `cache sync` handles bidirectional updates

## Configuration

Cache settings in `~/.config/gsheet-cli/config.toml`:

```toml
[cache]
enabled = true
db_path = "~/.config/gsheet-cli/cache.db"
ttl_seconds = 300
auto_sync = true
max_cached_spreadsheets = 100
```

| Setting | Default | Description |
|---------|---------|-------------|
| `enabled` | true | Enable/disable caching |
| `db_path` | ~/.config/gsheet-cli/cache.db | Database location |
| `ttl_seconds` | 300 | Cache TTL in seconds |
| `auto_sync` | true | Auto-sync on startup |
| `max_cached_spreadsheets` | 100 | Maximum spreadsheets to cache |

## Examples

### Typical Workflow

```bash
# Pull latest data
gsheet -p mysheet cache pull

# Work offline
gsheet --no-cache -p mysheet range get "A1:D10"  # Uses cache
gsheet -p mysheet cell set "A1" "Updated"         # Marks as dirty

# Push changes when online
gsheet -p mysheet cache push
```

### Batch Operations

```bash
# Pull all data for faster batch operations
gsheet -p mysheet cache pull

# Multiple reads from cache (fast)
for sheet in Sheet1 Sheet2 Sheet3; do
  gsheet -p mysheet range get "$sheet!A1:Z100"
done
```

### Clear and Refresh

```bash
# Clear stale cache
gsheet cache invalidate SPREADSHEET_ID

# Pull fresh data
gsheet -s SPREADSHEET_ID cache pull
```

## See Also

- [Caching Guide](../guides/caching.md) - In-depth caching strategies
- [Configuration Reference](../reference/configuration.md)
