# Reference

Technical reference documentation for gsheet-cli.

## Reference Documents

### [Configuration](configuration.md)

Complete reference for all configuration options.

- Authentication settings
- Cache configuration
- Output preferences
- Profile management

### [Output Formats](output-formats.md)

Guide to the available output formats.

- Table format
- JSON format
- CSV format
- Format-specific options

### [A1 Notation](a1-notation.md)

Reference for Google Sheets A1 notation.

- Cell references
- Range references
- Named ranges
- Sheet-qualified references

## Quick Reference

### Global Flags

| Flag | Short | Description |
|------|-------|-------------|
| `--spreadsheet` | `-s` | Spreadsheet ID |
| `--profile` | `-p` | Named profile |
| `--output` | `-o` | Output format |
| `--config` | `-c` | Config file path |
| `--no-cache` | | Accepted for compatibility; reads are always live |
| `--quiet` | `-q` | Suppress output |
| `--verbose` | `-v` | Increase verbosity |

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Authentication error |
| 3 | API error |
| 4 | Invalid input |

### Environment Variables

| Variable | Description |
|----------|-------------|
| `GSHEET_CONFIG` | Config file path |
| `GSHEET_SPREADSHEET` | Default spreadsheet ID |
| `GSHEET_PROFILE` | Default profile |
| `GSHEET_OUTPUT` | Default output format |
