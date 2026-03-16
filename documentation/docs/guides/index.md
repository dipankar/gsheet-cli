# Guides

In-depth tutorials and guides for getting the most out of gsheet-cli.

## Available Guides

### [Working with Profiles](profiles.md)

Learn how to set up and use named profiles for quick access to your spreadsheets.

- Creating and managing profiles
- Switching between spreadsheets
- Team collaboration workflows

### [Caching System](caching.md)

Master the DuckDB-powered caching system for faster operations and offline access.

- How caching works
- Sync strategies
- Performance optimization

### [MCP Server](mcp-server.md)

Integrate gsheet-cli with Claude and other AI assistants using the Model Context Protocol.

- Starting the MCP server
- Available tools
- Claude Desktop integration

### [Automation & Scripting](scripting.md)

Automate your Google Sheets workflows with shell scripts and CI/CD pipelines.

- Bash scripting examples
- CI/CD integration
- Error handling patterns

## Quick Tips

### Use Profiles for Speed

```bash
# Instead of typing IDs every time
gsheet -s "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms" sheet list

# Create a profile once
gsheet config profile add work --spreadsheet "1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms"

# Use it everywhere
gsheet -p work sheet list
```

### Export Data Quickly

```bash
# Export to CSV
gsheet -p work -o csv range get "Sheet1!A:Z" > data.csv

# Export to JSON
gsheet -p work -o json range get "A1:D100" > data.json
```

### Batch Operations

```bash
# Pre-cache data for faster batch reads
gsheet -p work cache pull

# Then run multiple operations quickly
gsheet -p work range get "Sheet1!A1:Z100"
gsheet -p work range get "Sheet2!A1:Z100"
gsheet -p work range get "Sheet3!A1:Z100"
```
