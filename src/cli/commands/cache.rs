//! Cache management commands

use crate::cache::sync::{needs_refresh, SyncManager, SyncResult, SyncStatus};
use crate::cli::args::{CacheArgs, CacheCommands, Cli};
use crate::cli::commands::{create_cache_db, create_client, get_spreadsheet_id};
use crate::cli::output::{format_cache_stats, format_sync_result, print_progress, print_success};
use crate::config::{AppConfig, OutputFormat};
use crate::error::{Error, Result};

pub async fn execute(args: CacheArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;

    match args.command {
        CacheCommands::Status => status(&config, cli.output),
        CacheCommands::Sync { spreadsheet } => {
            run_sync(&config, spreadsheet, cli, SyncKind::Sync).await
        }
        CacheCommands::Pull { spreadsheet } => {
            run_sync(&config, spreadsheet, cli, SyncKind::Pull).await
        }
        CacheCommands::Push { spreadsheet } => {
            run_sync(&config, spreadsheet, cli, SyncKind::Push).await
        }
        CacheCommands::Invalidate { spreadsheet } => invalidate(&config, spreadsheet),
        CacheCommands::Clear => clear(&config),
    }
}

fn status(config: &AppConfig, output: OutputFormat) -> Result<()> {
    if !config.cache.enabled {
        if output == OutputFormat::Json {
            println!("{}", serde_json::json!({ "enabled": false }));
        } else {
            println!("Cache is disabled");
        }
        return Ok(());
    }

    let db = create_cache_db(config)?;
    let stats = db.get_stats()?;
    let ttl = config.cache.ttl_seconds;
    let spreadsheets = db.list_spreadsheets()?;

    if output == OutputFormat::Json {
        let entries: Vec<_> = spreadsheets
            .iter()
            .map(|ss| {
                serde_json::json!({
                    "id": ss.id,
                    "title": ss.title,
                    "last_synced_at": ss.last_synced_at,
                    "stale": needs_refresh(ss.last_synced_at.as_deref(), ttl),
                })
            })
            .collect();
        let value = serde_json::json!({
            "enabled": true,
            "ttl_seconds": ttl,
            "spreadsheet_count": stats.spreadsheet_count,
            "sheet_count": stats.sheet_count,
            "cell_count": stats.cell_count,
            "dirty_cell_count": stats.dirty_cell_count,
            "spreadsheets": entries,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }

    println!("{}", format_cache_stats(&stats));
    if !spreadsheets.is_empty() {
        println!("\nCached spreadsheets (TTL {}s):", ttl);
        for ss in spreadsheets {
            let stale = needs_refresh(ss.last_synced_at.as_deref(), ttl);
            let synced = ss
                .last_synced_at
                .unwrap_or_else(|| "never (invalidated)".to_string());
            println!(
                "  {} ({}) - last synced: {}{}",
                ss.title,
                ss.id,
                synced,
                if stale { " [stale]" } else { "" }
            );
        }
    }

    Ok(())
}

#[derive(Clone, Copy)]
enum SyncKind {
    Sync,
    Pull,
    Push,
}

async fn run_sync(
    config: &AppConfig,
    spreadsheet: Option<String>,
    cli: &Cli,
    kind: SyncKind,
) -> Result<()> {
    if !config.cache.enabled {
        return Err(Error::Usage(
            "the cache is disabled (cache.enabled = false in the config)".into(),
        ));
    }

    let spreadsheet_id = match spreadsheet {
        Some(id) => id,
        None => get_spreadsheet_id(cli, config)?,
    };

    let db = create_cache_db(config)?;
    let client = create_client(config).await?;
    let sync_manager = SyncManager::new(&db, &client);

    let result = match kind {
        SyncKind::Sync => {
            print_progress(&format!("Syncing spreadsheet {}...", spreadsheet_id));
            sync_manager.sync(&spreadsheet_id).await?
        }
        SyncKind::Pull => {
            print_progress(&format!("Pulling data from {}...", spreadsheet_id));
            sync_manager.pull(&spreadsheet_id).await?
        }
        SyncKind::Push => {
            print_progress(&format!("Pushing local changes to {}...", spreadsheet_id));
            sync_manager.push(&spreadsheet_id).await?
        }
    };

    print_sync_result(&spreadsheet_id, &result, cli.output)?;

    if result.status != SyncStatus::Success {
        return Err(Error::Other(format!(
            "sync {}: {}",
            result.status,
            result.error.as_deref().unwrap_or("unknown error")
        )));
    }
    Ok(())
}

fn print_sync_result(
    spreadsheet_id: &str,
    result: &SyncResult,
    output: OutputFormat,
) -> Result<()> {
    if output == OutputFormat::Json {
        let value = serde_json::json!({
            "spreadsheet_id": spreadsheet_id,
            "status": result.status.to_string(),
            "cells_synced": result.cells_synced,
            "sheets_synced": result.sheets_synced,
            "duration_ms": result.duration_ms as u64,
            "error": result.error,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
    } else {
        println!("{}", format_sync_result(result));
    }
    Ok(())
}

fn invalidate(config: &AppConfig, spreadsheet: Option<String>) -> Result<()> {
    if !config.cache.enabled {
        return Err(Error::Usage(
            "the cache is disabled (cache.enabled = false in the config)".into(),
        ));
    }

    let db = create_cache_db(config)?;

    match spreadsheet {
        Some(id) => {
            db.delete_spreadsheet(&id)?;
            print_success(&format!("Invalidated cache for {}", id));
        }
        None => {
            db.clear_all()?;
            print_success("Invalidated all cached data");
        }
    }

    Ok(())
}

fn clear(config: &AppConfig) -> Result<()> {
    let db = create_cache_db(config)?;
    db.clear_all()?;
    print_success("Cleared all cached data");
    Ok(())
}
