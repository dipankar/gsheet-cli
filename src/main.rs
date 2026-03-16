use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod api;
mod auth;
mod cache;
mod cli;
mod config;
mod error;
mod mcp;

use cli::{args::Cli, commands};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .init();

    let cli = Cli::parse();

    // Set verbosity level
    if cli.verbose > 0 {
        tracing::debug!("Verbosity level: {}", cli.verbose);
    }

    // Execute command
    match &cli.command {
        cli::args::Commands::Auth(args) => commands::auth::execute(args.clone(), &cli).await?,
        cli::args::Commands::Sheet(args) => commands::sheet::execute(args.clone(), &cli).await?,
        cli::args::Commands::Cell(args) => commands::cell::execute(args.clone(), &cli).await?,
        cli::args::Commands::Range(args) => commands::range::execute(args.clone(), &cli).await?,
        cli::args::Commands::Format(args) => commands::format::execute(args.clone(), &cli).await?,
        cli::args::Commands::Chart(args) => commands::chart::execute(args.clone(), &cli).await?,
        cli::args::Commands::Pivot(args) => commands::pivot::execute(args.clone(), &cli).await?,
        cli::args::Commands::Script(args) => commands::script::execute(args.clone(), &cli).await?,
        cli::args::Commands::Cache(args) => commands::cache::execute(args.clone(), &cli).await?,
        cli::args::Commands::Config(args) => commands::config::execute(args.clone(), &cli).await?,
        cli::args::Commands::Mcp(args) => mcp::server::run(args.clone(), &cli).await?,
        cli::args::Commands::Completions(args) => commands::completions::execute(args.clone())?,
    }

    Ok(())
}
