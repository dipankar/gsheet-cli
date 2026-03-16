# auth

Authentication management commands.

## Commands

### auth login

Authenticate with Google Sheets API.

```bash
gsheet auth login [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--service-account <PATH>` | Path to service account key JSON |
| `--client-secret <PATH>` | Path to OAuth client secret JSON |

**Examples:**

```bash
# OAuth login (opens browser)
gsheet auth login

# OAuth with custom client secret
gsheet auth login --client-secret ~/credentials/client_secret.json

# Service account login
gsheet auth login --service-account ~/credentials/service-account.json
```

### auth logout

Clear stored credentials.

```bash
gsheet auth logout
```

### auth status

Show current authentication status.

```bash
gsheet auth status
```

**Example output:**

```
Authentication Status:
  Method: OAuth 2.0
  Status: Authenticated
  Email: user@example.com
  Expires: 2024-01-15 10:30:00 UTC
```

## Authentication Methods

### OAuth 2.0

Best for interactive use. Requires:

1. Google Cloud project with Sheets API enabled
2. OAuth 2.0 Desktop app credentials

**Setup:**

1. Create credentials in Google Cloud Console
2. Download client_secret.json
3. Run `gsheet auth login`

### Service Account

Best for automation and servers. Requires:

1. Google Cloud project with Sheets API enabled
2. Service account with appropriate permissions
3. Service account key JSON file

**Important:** Share your spreadsheets with the service account email.

## Token Storage

OAuth tokens are stored in:

- Linux/macOS: `~/.config/gsheet-cli/tokens/`
- Windows: `%APPDATA%\gsheet-cli\tokens\`

## See Also

- [Authentication Guide](../getting-started/authentication.md)
- [Configuration Reference](../reference/configuration.md)
