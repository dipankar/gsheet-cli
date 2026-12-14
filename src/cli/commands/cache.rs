//! Cache management commands

use crate::cache::sync::SyncManager;
use crate::cli::args::{CacheArgs, CacheCommands, Cli};
use crate::cli::commands::{create_cache_db, create_client, get_spreadsheet_id};
use crate::cli::output::{format_cache_stats, format_sync_result, print_success};
use crate::config::AppConfig;
use crate::error::Result;

pub async fn execute(args: CacheArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;

    match args.command {
        CacheCommands::Status => {
            status(&config)?;
        }
        CacheCommands::Sync { spreadsheet } => {
            sync(
                &config,
                spreadsheet.or_else(|| cli.spreadsheet.clone()),
                cli,
            )
            .await?;
        }
        CacheCommands::Pull { spreadsheet } => {
            pull(
                &config,
                spreadsheet.or_else(|| cli.spreadsheet.clone()),
                cli,
            )
            .await?;
        }
        CacheCommands::Push { spreadsheet } => {
            push(
                &config,
                spreadsheet.or_else(|| cli.spreadsheet.clone()),
                cli,
            )
            .await?;
        }
        CacheCommands::Invalidate { spreadsheet } => {
            invalidate(&config, spreadsheet)?;
        }
        CacheCommands::Clear => {
            clear(&config)?;
        }
    }

    Ok(())
}

fn status(config: &AppConfig) -> Result<()> {
    if !config.cache.enabled {
        println!("Cache is disabled");
        return Ok(());
    }

    let db = create_cache_db(config)?;
    let stats = db.get_stats()?;

    println!("{}", format_cache_stats(&stats));

    // Show cached spreadsheets
    let spreadsheets = db.list_spreadsheets()?;
    if !spreadsheets.is_empty() {
        println!("\nCached spreadsheets:");
        for ss in spreadsheets {
            let synced = ss.last_synced_at.unwrap_or_else(|| "never".to_string());
            println!("  {} ({}) - last synced: {}", ss.title, ss.id, synced);
        }
    }

    Ok(())
}

async fn sync(config: &AppConfig, spreadsheet: Option<String>, cli: &Cli) -> Result<()> {
    if !config.cache.enabled {
        println!("Cache is disabled");
        return Ok(());
    }

    let spreadsheet_id = match spreadsheet {
        Some(id) => id,
        None => get_spreadsheet_id(cli, config)?,
    };

    println!("Syncing spreadsheet {}...", spreadsheet_id);

    let db = create_cache_db(config)?;
    let client = create_client(config).await?;
    let sync_manager = SyncManager::new(&db, &client);

    let result = sync_manager.sync(&spreadsheet_id).await?;

    println!("{}", format_sync_result(&result));
    Ok(())
}

async fn pull(config: &AppConfig, spreadsheet: Option<String>, cli: &Cli) -> Result<()> {
    if !config.cache.enabled {
        println!("Cache is disabled");
        return Ok(());
    }

    let spreadsheet_id = match spreadsheet {
        Some(id) => id,
        None => get_spreadsheet_id(cli, config)?,
    };

    println!("Pulling data from {}...", spreadsheet_id);

    let db = create_cache_db(config)?;
    let client = create_client(config).await?;
    let sync_manager = SyncManager::new(&db, &client);

    let result = sync_manager.pull(&spreadsheet_id).await?;

    println!("{}", format_sync_result(&result));
    Ok(())
}

async fn push(config: &AppConfig, spreadsheet: Option<String>, cli: &Cli) -> Result<()> {
    if !config.cache.enabled {
        println!("Cache is disabled");
        return Ok(());
    }

    let spreadsheet_id = match spreadsheet {
        Some(id) => id,
        None => get_spreadsheet_id(cli, config)?,
    };

    println!("Pushing local changes to {}...", spreadsheet_id);

    let db = create_cache_db(config)?;
    let client = create_client(config).await?;
    let sync_manager = SyncManager::new(&db, &client);

    let result = sync_manager.push(&spreadsheet_id).await?;

    println!("{}", format_sync_result(&result));
    Ok(())
}

fn invalidate(config: &AppConfig, spreadsheet: Option<String>) -> Result<()> {
    if !config.cache.enabled {
        println!("Cache is disabled");
        return Ok(());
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
