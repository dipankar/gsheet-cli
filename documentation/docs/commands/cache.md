# cache

Local cache management commands.

gsheet-cli stores snapshots in DuckDB. You can query the snapshot offline with a DuckDB client.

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

### Reads and writes

- Read commands such as `range get` and `cell get` always fetch live values from the Sheets API.
- A successful write such as `cell set` updates the spreadsheet through the API and invalidates its local snapshot.
- Run `cache pull` to refresh the snapshot.

### Cache TTL

`cache status` marks the snapshot as stale once its age exceeds the configured TTL
(default 300 seconds). This does not change where read commands get their values.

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

### Take a snapshot and read live data

```bash
# Save the current spreadsheet in DuckDB
gsheet -p mysheet cache pull

# Read directly from Google Sheets, even after a pull
gsheet -p mysheet range get "A1:D10"

# Check when the local snapshot was last refreshed
gsheet cache status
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
