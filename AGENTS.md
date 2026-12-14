# AGENTS.md

Guidance for coding agents (and humans) working on gsheet-cli: an unofficial Google Sheets CLI and MCP server with a local DuckDB cache. The binary is `gsheet`.

## Commands

There is no CI workflow yet (see the open CI issue). Run these from the repository root before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release        # binary at target/release/gsheet
```

The first build compiles the bundled DuckDB (`duckdb` with the `bundled` feature), which takes several minutes. Tests never call Google: HTTP is mocked with `wiremock` (see `tests/http_mock.rs`, which uses `SheetsClient::with_token_and_base_url`), and the cache tests use `CacheDb::open_in_memory()`.

The docs site lives in `documentation/` (MkDocs, `documentation/mkdocs.yml`).

## Layout

- `src/main.rs`: entry point, logging (stderr), output-format resolution, error reporting and exit codes
- `src/cli/args.rs`: all clap definitions; `src/cli/commands/`: one file per command group (`sheet`, `cell`, `range`, `format`, `chart`, `pivot`, `script`, `cache`, `config`, `auth`, `completions`); `src/cli/output.rs`: table/CSV/JSON formatting
- `src/api/`: Sheets and Apps Script calls (`client.rs`), retries/backoff and Google error mapping (`http.rs`), A1 types (`types.rs`)
- `src/auth/`: OAuth and service-account authentication
- `src/cache/`: DuckDB cache (`db.rs`, `schema.rs`, `operations.rs`) and pull/push sync (`sync.rs`)
- `src/config/`: config file and environment variables (`GSHEET_*`)
- `src/mcp/`: MCP server (stdio in `server.rs`, HTTP in `http_transport.rs`, tools in `tools.rs`)
- `src/error.rs`: error types, error codes and exit-code mapping
- `tests/`: integration tests against mocked HTTP

## Conventions

The CLIs in this family share a contract: JSON results on stdout; errors on stderr as `{"error": {"code", "message", "hint"}}`; exit codes `0` ok, `1` general, `2` usage, `3` auth, `4` not found, `5` rate limited, `6` network; retries with backoff; `--dry-run` for writes.

Where gsheet-cli differs today:

- The default output format is `table`. Pass `-o json` (or set `GSHEET_OUTPUT=json` or `output.format` in the config file) to get JSON on stdout.
- Errors are JSON on stderr only in JSON mode; otherwise they print as `Error: ...` and `Hint: ...`.
- There is no `--dry-run` yet (issue #3), and `--no-cache` does nothing (issue #4).
- HTTP 5xx maps to exit code `1`.

Don't change these in passing: they're being decided across all the CLIs in https://github.com/dipankar/.github/discussions/3.

Other rules:

- Logs and progress messages go to stderr, never stdout; stdout must stay parseable (and is the MCP stdio stream in `gsheet mcp`).
- Every error must exit non-zero with the right code from `src/error.rs`.
- Non-interactive commands and the MCP server must never start a browser OAuth flow.
- Successful writes must invalidate the local cache for that spreadsheet.
- Add a test with each change, and a CHANGELOG.md entry for user-visible changes.

## Don't touch

- `README.md` and the version in `Cargo.toml` (the maintainer handles releases).
- Real credentials: never commit service-account keys, OAuth client secrets or tokens, and never call the real Google APIs from tests.
- `Cargo.lock` beyond what your change needs.

## Picking work

Open issues labelled `agent-ready` name the files involved and say what "done" means. Find them on the roadmap board: https://github.com/users/dipankar/projects/4 (or filter this repository's issues by the `agent-ready` label). Comment on the issue to claim it, keep the pull request to one issue, and say in the PR how you tested it.

Contributing guide: https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md
