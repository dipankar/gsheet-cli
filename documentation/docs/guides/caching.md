# Caching System

gsheet-cli can keep a local snapshot of a spreadsheet in a DuckDB database. The
snapshot is filled explicitly with `cache pull` (or `cache sync`) and can be
queried with any DuckDB client.

## What the cache does and does not do

- **Reads always go to the Sheets API.** `range get`, `cell get`, `sheet list`
  and the MCP `read_range` tool never answer from the cache, so they can't
  return stale data.
- **Every successful write invalidates the cache for that spreadsheet.** After
  `cell set`, `range set/clear`, `cell append`, any formatting, sheet, chart or
  pivot change (CLI or MCP), the cached cell values for that spreadsheet are
  dropped and it is marked as never synced. A failed write leaves the cache
  untouched. If the cache file can't be opened (for example another process
  holds the DuckDB lock), a warning is printed on stderr telling you to run
  `gsheet cache invalidate <ID>`. Apps Script runs (`script run`, MCP
  `run_macro`) and edits made outside gsheet-cli are not tracked: run
  `cache pull` or `cache invalidate` after them.
- **`cache pull` replaces the snapshot.** Cells cleared remotely and sheets
  deleted remotely are removed from the cache. All sheets are fetched with one
  `values.batchGet` request.
- **`cache push` is all-or-nothing.** Dirty cells are sent in one
  `values.batchUpdate` request; their dirty flags are cleared only if it
  succeeds.
- **TTL is a staleness marker.** `cache status` flags a spreadsheet as stale
  when its last sync is older than `cache.ttl_seconds` (or it was invalidated by
  a write). A TTL of `0` disables time-based expiry.

The `--no-cache` flag is accepted for compatibility; since reads are always
live it currently changes nothing.

## Configuration

```toml
[cache]
enabled = true          # set false to disable cache commands and invalidation
ttl_seconds = 300       # staleness threshold shown by `cache status`
db_path = "/path/to/cache.duckdb"  # optional
```

Default location: the platform data directory, e.g.
`~/.local/share/gsheet-cli/cache.duckdb` on Linux and
`~/Library/Application Support/com.gsheet-cli.gsheet-cli/cache.duckdb` on macOS.

## Commands

```bash
gsheet cache status                  # counts, last sync time, stale flag
gsheet -o json cache status          # same, as JSON
gsheet -p mysheet cache pull         # remote -> local snapshot
gsheet -p mysheet cache push         # dirty local cells -> remote
gsheet -p mysheet cache sync         # push, then pull
gsheet cache invalidate SPREADSHEET_ID
gsheet cache clear
```

`cache pull`, `push` and `sync` exit non-zero if the sync fails or is only
partial (see the exit-code table in the README).

## Querying the snapshot

```bash
duckdb ~/.local/share/gsheet-cli/cache.duckdb \
  "SELECT row, col, value FROM cells WHERE spreadsheet_id = 'SPREADSHEET_ID' ORDER BY row, col"
```

| Table | Purpose |
|-------|---------|
| `spreadsheets` | Spreadsheet metadata and `last_synced_at` |
| `sheets` | Sheet properties |
| `cells` | Cell values (0-based `row`/`col`) and the `is_dirty` flag |
| `cell_formats` | Cell formatting (reserved) |
| `sync_history` | Sync log (reserved) |

## Troubleshooting

```bash
# Rebuild the snapshot for one spreadsheet
gsheet cache invalidate SPREADSHEET_ID
gsheet -s SPREADSHEET_ID cache pull

# Start over
gsheet cache clear
```

## See Also

- [cache command](../commands/cache.md)
- [Configuration Reference](../reference/configuration.md)
