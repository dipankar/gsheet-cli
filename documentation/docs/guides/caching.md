# Caching System

gsheet-cli includes a powerful caching system built on DuckDB, providing fast local access and offline capabilities.

## How Caching Works

```
┌─────────────────────────────────────────────────────────────────┐
│                        gsheet-cli                                │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────┐    ┌──────────────┐    ┌───────────────────────┐  │
│  │ Command  │───▶│   DuckDB     │───▶│  Google Sheets API    │  │
│  │          │◀───│   Cache      │◀───│                       │  │
│  └──────────┘    └──────────────┘    └───────────────────────┘  │
│                                                                  │
│  Read:  Cache first, API if stale                               │
│  Write: API first, update cache                                  │
│  Sync:  Bidirectional merge                                      │
└─────────────────────────────────────────────────────────────────┘
```

### Read Operations

1. Check if data exists in cache
2. If cached and fresh (within TTL), return from cache
3. If stale or missing, fetch from API and update cache

### Write Operations

1. Write to Google Sheets API
2. Update local cache
3. Mark as synced

### Offline Mode

When offline, gsheet-cli can:

- Read from cached data
- Queue writes locally (marked as "dirty")
- Sync when connection is restored

## Configuration

### Enable/Disable Caching

```bash
# Via command
gsheet config set cache.enabled true

# Or in config file
[cache]
enabled = true
```

### Set Cache TTL

```bash
# 5 minutes (default)
gsheet config set cache.ttl_seconds 300

# 1 hour for stable data
gsheet config set cache.ttl_seconds 3600

# Disable TTL expiration
gsheet config set cache.ttl_seconds 0
```

### Cache Location

Default: `~/.config/gsheet-cli/cache.db`

```bash
# Custom location
gsheet config set cache.db_path /path/to/cache.db
```

## Cache Operations

### Check Status

```bash
gsheet cache status
```

Output:

```
Cache Status:
  Location: /home/user/.config/gsheet-cli/cache.db
  Size: 2.4 MB
  Spreadsheets cached: 3
  Total cells: 15,420
  Dirty cells: 12
  Last sync: 2024-01-15 10:30:00 UTC
```

### Sync Cache

```bash
# Full sync (push + pull)
gsheet -p mysheet cache sync

# Pull only (remote → local)
gsheet -p mysheet cache pull

# Push only (local → remote)
gsheet -p mysheet cache push
```

### Clear Cache

```bash
# Clear specific spreadsheet
gsheet cache invalidate SPREADSHEET_ID

# Clear all cached data
gsheet cache clear
```

### Bypass Cache

```bash
# Skip cache for a single operation
gsheet --no-cache -p mysheet range get "A1:D10"
```

## Performance Optimization

### Pre-cache for Batch Operations

```bash
# Pull all data first
gsheet -p mysheet cache pull

# Run multiple operations (all from cache)
gsheet -p mysheet range get "Sheet1!A1:Z100"
gsheet -p mysheet range get "Sheet2!A1:Z100"
gsheet -p mysheet range get "Sheet3!A1:Z100"
```

### Optimal TTL Settings

| Use Case | Recommended TTL |
|----------|-----------------|
| Real-time data | 30-60 seconds |
| Frequently updated | 300 seconds (5 min) |
| Daily reports | 3600 seconds (1 hour) |
| Reference data | 86400 seconds (1 day) |

### Auto-Sync

Enable auto-sync to pull fresh data on startup:

```toml
[cache]
auto_sync = true
```

## Dirty Tracking

When you modify data locally, cells are marked as "dirty":

```bash
# Make a local change
gsheet -p mysheet cell set "A1" "New Value"

# Check for dirty cells
gsheet cache status
# Shows: Dirty cells: 1

# Push changes to remote
gsheet -p mysheet cache push
# Shows: Dirty cells: 0
```

## Conflict Resolution

When the same cell is modified locally and remotely:

1. **Pull first**: `cache pull` overwrites local with remote
2. **Push first**: `cache push` overwrites remote with local
3. **Sync**: Attempts merge, remote wins on conflict

For critical data, always pull before making changes:

```bash
gsheet -p mysheet cache pull
# Make changes
gsheet -p mysheet cell set "A1" "Value"
gsheet -p mysheet cache push
```

## Troubleshooting

### Cache Corruption

If you encounter cache errors:

```bash
# Clear and rebuild
gsheet cache clear
gsheet -p mysheet cache pull
```

### Sync Failures

```bash
# Check status
gsheet cache status

# Force fresh pull
gsheet cache invalidate SPREADSHEET_ID
gsheet -s SPREADSHEET_ID cache pull
```

### Large Spreadsheets

For very large spreadsheets:

1. Increase cache limit:
   ```toml
   [cache]
   max_cached_spreadsheets = 200
   ```

2. Cache specific ranges:
   ```bash
   gsheet -p mysheet range get "ImportantSheet!A1:Z1000"
   ```

## Database Schema

The cache uses these DuckDB tables:

| Table | Purpose |
|-------|---------|
| `spreadsheets` | Spreadsheet metadata |
| `sheets` | Sheet properties |
| `cells` | Cell values and formulas |
| `cell_formats` | Cell formatting |
| `sync_history` | Sync operations log |

## Best Practices

1. **Regular syncs**: Run `cache sync` periodically
2. **Check before push**: Review dirty cells before pushing
3. **Use appropriate TTL**: Match TTL to data change frequency
4. **Monitor cache size**: Clear old data if storage is limited
5. **Backup important changes**: Don't rely solely on cache for critical data

## See Also

- [cache command](../commands/cache.md)
- [Configuration Reference](../reference/configuration.md)
