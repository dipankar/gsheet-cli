# Authentication

gsheet-cli supports two authentication methods:

1. **OAuth 2.0** - Interactive login for personal use
2. **Service Account** - Non-interactive for automation and servers

## Prerequisites

### Create a Google Cloud Project

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Create a new project or select an existing one
3. Enable the following APIs:
   - Google Sheets API
   - Google Apps Script API (if using script commands)

### Create Credentials

=== "OAuth 2.0 (Recommended for Personal Use)"

    1. Go to **APIs & Services** > **Credentials**
    2. Click **Create Credentials** > **OAuth client ID**
    3. Select **Desktop app** as application type
    4. Download the JSON file
    5. Save it as `client_secret.json`

=== "Service Account (For Automation)"

    1. Go to **APIs & Services** > **Credentials**
    2. Click **Create Credentials** > **Service account**
    3. Fill in service account details
    4. Click **Create and Continue**
    5. Grant **Editor** role (or custom role with Sheets permissions)
    6. Go to the service account > **Keys** > **Add Key** > **Create new key**
    7. Select **JSON** and download
    8. Share your spreadsheets with the service account email

## OAuth 2.0 Login

For interactive use, OAuth is the simplest option:

```bash
# Using default browser-based flow
gsheet auth login

# Specify custom client secret location
gsheet auth login --client-secret /path/to/client_secret.json
```

This will:

1. Open your default browser
2. Ask you to sign in to Google
3. Request permission to access Google Sheets
4. Store tokens locally for future use

### Token Storage

OAuth tokens are cached at:

- **Linux/macOS**: `~/.config/gsheet-cli/tokens/`
- **Windows**: `%APPDATA%\gsheet-cli\tokens\`

## Service Account Login

For automation, CI/CD, or server environments:

```bash
gsheet auth login --service-account /path/to/service-account-key.json
```

!!! warning "Share Your Spreadsheets"
    Service accounts have their own Google identity. You must share your spreadsheets with the service account email (e.g., `mybot@myproject.iam.gserviceaccount.com`) for access.

## Check Auth Status

Verify your authentication:

```bash
gsheet auth status
```

Example output:

```
Authentication Status:
  Method: OAuth 2.0
  Status: Authenticated
  Email: user@example.com
  Expires: 2024-01-15 10:30:00 UTC
```

## Logout

Clear stored credentials:

```bash
gsheet auth logout
```

## Configuration

Authentication settings are stored in `~/.config/gsheet-cli/config.toml`:

```toml
[auth]
method = "oauth"  # or "service_account"
oauth_client_secret_path = "/path/to/client_secret.json"
service_account_key_path = "/path/to/service-account.json"
token_cache_path = "~/.config/gsheet-cli/tokens"
```

## Required Scopes

gsheet-cli requests the following OAuth scopes:

| Scope | Purpose |
|-------|---------|
| `spreadsheets` | Read and write spreadsheet data |
| `drive.file` | Access files created by the app |
| `script.projects` | Manage Apps Script projects |
| `script.deployments` | Manage script deployments |

## Troubleshooting

### "Access Denied" Error

- Ensure the Sheets API is enabled in your Google Cloud project
- Check that your spreadsheet is shared with the authenticated user/service account

### "Invalid Client" Error

- Verify your client_secret.json is valid
- Ensure you're using Desktop app credentials (not Web app)

### Token Expired

OAuth tokens auto-refresh. If you encounter issues:

```bash
gsheet auth logout
gsheet auth login
```

## Next Steps

- [Quick Start Guide](quickstart.md) - Start using gsheet-cli
- [Working with Profiles](../guides/profiles.md) - Set up named profiles
