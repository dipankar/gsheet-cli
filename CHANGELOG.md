# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Deprecated

- `--no-cache` is hidden from help. Existing scripts can still pass it and will get a warning on stderr. Reads always use the Sheets API.

## [0.1.1] - 2026-12-14

### Fixed

- Logs were written to stdout at info level, corrupting JSON output and the MCP stdio stream; they now go to stderr (default level `warn`, raise with `-v`).
- Commands that failed (missing OAuth client secret, failed or partial cache sync) exited 0; every error now exits non-zero.
- Non-interactive commands and the MCP server could start a browser OAuth flow (printing to stdout and blocking) when the token was missing or its refresh failed; they now fail with exit code 3 and ask for `gsheet auth login`.
- `cache pull` merged into the old snapshot, so cells cleared or sheets deleted remotely stayed cached; it now replaces the snapshot in one transaction using a single `values.batchGet`.
- `cache push` cleared dirty flags even when updates failed, silently dropping local edits; it now sends one `values.batchUpdate` and keeps the flags on failure.
- `range find` reported cell references relative to the range (a match in `B5` showed as `A1`).
- A1 parsing: sheet names containing `!` or `'`, reversed ranges (`C5:A1`), `$A$1` references, and overlong column letters (previously an integer overflow).
- CSV input with ragged rows was rejected.
- `sheet delete` without `--force` in a non-interactive shell printed "Cancelled" and exited 0; it now fails with a usage error. The prompt goes to stderr.
- MCP: notifications no longer get a JSON-RPC response.
- `GSHEET_OUTPUT` and other `GSHEET_*` runtime variables no longer clash with config-file keys; `output.format` from the config file is now honoured.
- The OAuth token directory is only chmod-ed to 0700 when gsheet-cli creates it.

### Added

- Error contract: `{"error": {"code", "message", "hint"}}` on stderr in JSON mode and documented exit codes (0-6).
- Retries with exponential backoff and jitter on 429 (all calls) and 502/503/504/connection errors (idempotent calls only), honouring `Retry-After`; 10s connect timeout and an overall per-call timeout (`GSHEET_MAX_RETRIES`, `GSHEET_TIMEOUT_SECS`).
- Successful writes (CLI and MCP) invalidate the local cache for that spreadsheet; `cache status` shows a stale flag and supports `-o json`.
- MCP tools `append_rows`, `clear_range`, `find_in_range`, `rename_sheet`, `delete_sheet`; tool failures are returned with `isError: true` and the CLI error object.
- `GSHEET_SPREADSHEET`, `GSHEET_PROFILE`, `GSHEET_CONFIG`, `GSHEET_OUTPUT`, `GSHEET_SERVICE_ACCOUNT_KEY` environment variables; `--yes`/`-y` alias for `sheet delete --force`; `auth status -o json`.
- The config file is written with mode 0600.

### Changed

- MCP `write_range` and `create_sheet` return JSON text instead of a sentence.
- Apps Script errors now carry the HTTP status (e.g. 404 maps to exit code 4).

## [0.1.0] - 2024-12-19

### Added

- Initial release of gsheet-cli
- Full Google Sheets API support:
  - Read and write cells and ranges with A1 notation
  - Append rows to sheets
  - Pattern-based cell search with regex support
  - Batch update operations
- Sheet management:
  - Create, delete, rename, and duplicate sheets
  - Freeze/unfreeze panes
  - Column/row resizing and hiding
  - Tab coloring and protection
- Comprehensive cell formatting:
  - Text formatting (bold, italic, underline, strikethrough)
  - Background and text colors
  - Borders with custom styles
  - Alignment and text wrapping
  - Number formatting patterns
  - Cell merging/unmerging
- Chart support (14 types):
  - Basic: Line, bar, column, area, scatter, pie, combo
  - Advanced: Bubble, candlestick, histogram, treemap, scorecard, waterfall, org charts
- Pivot table management:
  - Create, update, refresh, and delete pivot tables
  - Column/row grouping with aggregation functions
- Google Apps Script integration:
  - Project creation and management
  - Function execution with JSON arguments
  - Version control and deployment management
  - Metrics and process monitoring
- DuckDB-powered local caching:
  - Bi-directional sync (pull/push)
  - TTL-based cache invalidation
  - Status monitoring
- Authentication:
  - OAuth 2.0 interactive flow
  - Service account JSON key support
  - Credential caching
- MCP (Model Context Protocol) server:
  - Stdio transport for AI assistant integration
  - HTTP and SSE transport options
- Configuration:
  - TOML-based configuration
  - Named spreadsheet profiles
  - XDG-compliant config paths
- Shell completions for bash, zsh, fish, and PowerShell
- Multiple output formats: table, JSON, CSV
