//! Authentication commands

use crate::auth::{
    check_credentials_sync, create_oauth_authenticator, delete_oauth_tokens, secure_token_file,
    validate_service_account_key, AuthManager, AuthProvider,
};
use crate::cli::args::{AuthArgs, AuthCommands, Cli};
use crate::cli::output::{format_auth_status, print_progress, print_success};
use crate::config::{AppConfig, AuthMethod, OutputFormat};
use crate::error::{ConfigError, Error, Result};

pub async fn execute(args: AuthArgs, cli: &Cli) -> Result<()> {
    let mut config = AppConfig::load(cli.config.as_ref())?;

    match args.command {
        AuthCommands::Login {
            service_account,
            client_secret,
        } => {
            login(&mut config, service_account, client_secret, cli).await?;
        }
        AuthCommands::Logout => {
            logout(&config)?;
        }
        AuthCommands::Status => {
            status(&config, cli.output)?;
        }
    }

    Ok(())
}

async fn login(
    config: &mut AppConfig,
    service_account: Option<std::path::PathBuf>,
    client_secret: Option<std::path::PathBuf>,
    cli: &Cli,
) -> Result<()> {
    if let Some(sa_path) = service_account {
        // Service account login
        let info = validate_service_account_key(&sa_path)?;

        config.auth.method = AuthMethod::ServiceAccount;
        config.auth.service_account_key_path = Some(sa_path.clone());

        // Test the authentication
        let auth = AuthManager::create_service_account(&sa_path).await?;
        let _token = auth.get_token().await?;

        config.save(cli.config.as_ref())?;

        print_success(&format!(
            "Logged in with service account: {}",
            info.client_email
        ));
    } else {
        // OAuth login
        let client_secret_path =
            client_secret.or_else(|| config.auth.oauth_client_secret_path.clone());

        let client_secret_path = match client_secret_path {
            Some(p) => p,
            None => {
                return Err(Error::Usage(
                    "No OAuth client secret specified. Use --client-secret <path> or --service-account <key.json>".into(),
                ));
            }
        };

        if !client_secret_path.exists() {
            return Err(ConfigError::FileNotFound(format!(
                "OAuth client secret {}",
                client_secret_path.display()
            ))
            .into());
        }

        config.auth.method = AuthMethod::OAuth;
        config.auth.oauth_client_secret_path = Some(client_secret_path.clone());

        let token_path = config.auth.token_path()?;

        print_progress("Starting OAuth flow...");

        // Create authenticator which will trigger the OAuth flow
        let auth = create_oauth_authenticator(&client_secret_path, &token_path).await?;

        // Request a token to trigger the auth flow
        let scopes = crate::auth::all_scopes();
        let _token = auth
            .token(&scopes)
            .await
            .map_err(|e| crate::error::AuthError::OAuth(e.to_string()))?;
        secure_token_file(&token_path);

        config.save(cli.config.as_ref())?;

        print_success("Successfully authenticated with OAuth");
    }

    Ok(())
}

fn logout(config: &AppConfig) -> Result<()> {
    match config.auth.method {
        AuthMethod::OAuth => {
            let token_path = config.auth.token_path()?;
            delete_oauth_tokens(&token_path)?;
            print_success("Logged out (OAuth tokens deleted)");
        }
        AuthMethod::ServiceAccount => {
            print_success("Service account credentials are stored in the key file.");
            print_success("To logout, remove the service account key file.");
        }
    }

    Ok(())
}

fn status(config: &AppConfig, output: OutputFormat) -> Result<()> {
    let status = check_credentials_sync(&config.auth);
    if output == OutputFormat::Json {
        let method = match status.method {
            Some(AuthMethod::OAuth) => "oauth",
            Some(AuthMethod::ServiceAccount) => "service_account",
            None => "none",
        };
        let value = serde_json::json!({
            "authenticated": status.is_authenticated,
            "method": method,
            "service_account_email": status.service_account_email,
            "token_path": status.token_path.as_ref().map(|p| p.display().to_string()),
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
    } else {
        println!("{}", format_auth_status(&status));
    }
    Ok(())
}
