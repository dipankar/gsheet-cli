//! Configuration commands

use crate::cli::args::{Cli, ConfigArgs, ConfigCommands, ProfileArgs, ProfileCommands};
use crate::cli::output::{print_error, print_success};
use crate::config::{AppConfig, OutputFormat, SpreadsheetProfile};
use crate::error::Result;

pub async fn execute(args: ConfigArgs, cli: &Cli) -> Result<()> {
    let mut config = AppConfig::load(cli.config.as_ref())?;

    match args.command {
        ConfigCommands::Show => {
            show(&config, cli.output)?;
        }
        ConfigCommands::Set { key, value } => {
            set(&mut config, &key, &value, cli)?;
        }
        ConfigCommands::Profile(profile_args) => {
            profile(&mut config, profile_args, cli)?;
        }
    }

    Ok(())
}

fn show(config: &AppConfig, output: OutputFormat) -> Result<()> {
    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(config)?);
        }
        _ => {
            println!("Authentication:");
            println!("  Method: {:?}", config.auth.method);
            if let Some(path) = &config.auth.oauth_client_secret_path {
                println!("  OAuth Client Secret: {}", path.display());
            }
            if let Some(path) = &config.auth.service_account_key_path {
                println!("  Service Account Key: {}", path.display());
            }

            println!("\nCache:");
            println!("  Enabled: {}", config.cache.enabled);
            println!("  TTL: {} seconds", config.cache.ttl_seconds);
            println!("  Auto Sync: {}", config.cache.auto_sync);
            if let Ok(path) = config.cache.db_path() {
                println!("  Database: {}", path.display());
            }

            println!("\nOutput:");
            println!("  Format: {:?}", config.output.format);
            println!("  Color: {:?}", config.output.color);

            if !config.spreadsheets.is_empty() {
                println!("\nSpreadsheet Profiles:");
                for (name, profile) in &config.spreadsheets {
                    println!("  {}:", name);
                    println!("    ID: {}", profile.id);
                    println!("    Name: {}", profile.name);
                    if let Some(sheet) = &profile.default_sheet {
                        println!("    Default Sheet: {}", sheet);
                    }
                }
            }
        }
    }

    Ok(())
}

fn set(config: &mut AppConfig, key: &str, value: &str, cli: &Cli) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();

    match parts.as_slice() {
        ["auth", "method"] => {
            config.auth.method = match value.to_lowercase().as_str() {
                "oauth" => crate::config::AuthMethod::OAuth,
                "service_account" | "serviceaccount" => crate::config::AuthMethod::ServiceAccount,
                _ => {
                    print_error("Invalid auth method. Use 'oauth' or 'service_account'");
                    return Ok(());
                }
            };
        }
        ["cache", "enabled"] => {
            config.cache.enabled = value.parse().unwrap_or(true);
        }
        ["cache", "ttl_seconds"] | ["cache", "ttl"] => {
            config.cache.ttl_seconds = value.parse().unwrap_or(300);
        }
        ["cache", "auto_sync"] => {
            config.cache.auto_sync = value.parse().unwrap_or(false);
        }
        ["output", "format"] => {
            config.output.format = match value.to_lowercase().as_str() {
                "table" => crate::config::OutputFormat::Table,
                "json" => crate::config::OutputFormat::Json,
                "csv" => crate::config::OutputFormat::Csv,
                _ => {
                    print_error("Invalid output format. Use 'table', 'json', or 'csv'");
                    return Ok(());
                }
            };
        }
        _ => {
            print_error(&format!("Unknown configuration key: {}", key));
            return Ok(());
        }
    }

    config.save(cli.config.as_ref())?;
    print_success(&format!("Set {} = {}", key, value));

    Ok(())
}

fn profile(config: &mut AppConfig, args: ProfileArgs, cli: &Cli) -> Result<()> {
    match args.command {
        ProfileCommands::Add {
            name,
            spreadsheet,
            description,
        } => {
            let profile = SpreadsheetProfile {
                id: spreadsheet,
                name: description.unwrap_or_else(|| name.clone()),
                default_sheet: None,
                last_synced: None,
                notes: None,
            };

            config.set_profile(name.clone(), profile);
            config.save(cli.config.as_ref())?;
            print_success(&format!("Added profile '{}'", name));
        }
        ProfileCommands::Remove { name } => {
            if config.remove_profile(&name).is_some() {
                config.save(cli.config.as_ref())?;
                print_success(&format!("Removed profile '{}'", name));
            } else {
                print_error(&format!("Profile '{}' not found", name));
            }
        }
        ProfileCommands::List => {
            if config.spreadsheets.is_empty() {
                println!("No profiles configured");
            } else {
                println!("Profiles:");
                for (name, profile) in &config.spreadsheets {
                    println!("  {} -> {} ({})", name, profile.name, profile.id);
                }
            }
        }
    }

    Ok(())
}
