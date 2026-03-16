# script

Google Apps Script project management.

## Commands

### script run

Execute an Apps Script function.

```bash
gsheet script run <SCRIPT_ID> <FUNCTION> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `SCRIPT_ID` | Script project ID |
| `FUNCTION` | Function name to execute |

**Options:**

| Option | Description |
|--------|-------------|
| `--args <JSON>` | Arguments as JSON array |
| `--dev-mode` | Execute HEAD version |

**Examples:**

```bash
# Run function without arguments
gsheet script run SCRIPT_ID "myFunction"

# Run with arguments
gsheet script run SCRIPT_ID "processData" --args '["sheet1", 100]'

# Run development version
gsheet script run SCRIPT_ID "testFunction" --dev-mode
```

### script create

Create a new Apps Script project.

```bash
gsheet script create --title <TITLE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--title <TITLE>` | Project title (required) |
| `--parent-id <ID>` | Bind to spreadsheet (optional) |

**Examples:**

```bash
# Create standalone project
gsheet script create --title "My Utilities"

# Create bound script
gsheet script create --title "Sheet Functions" --parent-id SPREADSHEET_ID
```

### script get

Get project metadata.

```bash
gsheet script get <SCRIPT_ID>
```

### script content

Get project source files.

```bash
gsheet script content <SCRIPT_ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--version <N>` | Specific version (default: HEAD) |

### script push

Push source files to project.

```bash
gsheet script push <SCRIPT_ID> --file <PATH>
```

**File Format (JSON):**

```json
{
  "files": [
    {
      "name": "Code",
      "type": "SERVER_JS",
      "source": "function myFunction() {\n  // code\n}"
    },
    {
      "name": "appsscript",
      "type": "JSON",
      "source": "{\"timeZone\":\"America/New_York\"}"
    }
  ]
}
```

### script functions

List functions in a script project.

```bash
gsheet script functions <SCRIPT_ID>
```

## Version Management

### script version create

Create a new version.

```bash
gsheet script version create <SCRIPT_ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--description <TEXT>` | Version description |

### script version list

List all versions.

```bash
gsheet script version list <SCRIPT_ID>
```

### script version get

Get a specific version.

```bash
gsheet script version get <SCRIPT_ID> <VERSION>
```

## Deployment Management

### script deploy create

Create a new deployment.

```bash
gsheet script deploy create <SCRIPT_ID> --version <N> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--version <N>` | Version number to deploy (required) |
| `--description <TEXT>` | Deployment description |

### script deploy list

List all deployments.

```bash
gsheet script deploy list <SCRIPT_ID>
```

### script deploy get

Get a specific deployment.

```bash
gsheet script deploy get <SCRIPT_ID> <DEPLOYMENT_ID>
```

### script deploy update

Update deployment to a new version.

```bash
gsheet script deploy update <SCRIPT_ID> <DEPLOYMENT_ID> --version <N> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--version <N>` | New version number (required) |
| `--description <TEXT>` | Updated description |

### script deploy delete

Delete a deployment.

```bash
gsheet script deploy delete <SCRIPT_ID> <DEPLOYMENT_ID>
```

## Monitoring

### script metrics

Get script execution metrics.

```bash
gsheet script metrics <SCRIPT_ID>
```

### script processes

List script execution processes.

```bash
gsheet script processes [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--script-id <ID>` | Filter by script ID |

## Examples

### Full Workflow

```bash
# Create a new project
gsheet script create --title "Data Processor" --parent-id SPREADSHEET_ID

# Push initial code
gsheet script push SCRIPT_ID --file functions.json

# Create a version
gsheet script version create SCRIPT_ID --description "v1.0 - Initial release"

# Deploy version 1
gsheet script deploy create SCRIPT_ID --version 1 --description "Production"

# Run a function
gsheet script run SCRIPT_ID "processAllData"

# Check metrics
gsheet script metrics SCRIPT_ID
```

### CI/CD Integration

```bash
#!/bin/bash
# deploy.sh

SCRIPT_ID="your_script_id"

# Push code
gsheet script push $SCRIPT_ID --file dist/code.json

# Create version
VERSION=$(gsheet script version create $SCRIPT_ID --description "Build $BUILD_NUMBER" | grep -oP 'version \K\d+')

# Update deployment
gsheet script deploy update $SCRIPT_ID $DEPLOY_ID --version $VERSION
```

## See Also

- [Automation Guide](../guides/scripting.md)
- [MCP Server](../guides/mcp-server.md) - AI integration
