use clap::{parser::ValueSource, CommandFactory, FromArgMatches};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod api;
mod auth;
mod cache;
mod cli;
mod config;
mod error;
mod mcp;

use cli::{args::Cli, commands};
use config::{AppConfig, OutputFormat};

#[tokio::main]
async fn main() {
    let matches = Cli::command().get_matches();
    let mut cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.exit(),
    };

    if cli.no_cache {
        eprintln!(
            "warning: --no-cache is deprecated and has no effect. Reads always use the Sheets API."
        );
    }

    // Logs and diagnostics always go to stderr so stdout carries only results
    // (and, for `gsheet mcp`, only JSON-RPC messages). RUST_LOG overrides -v.
    let default_level = match cli.verbose {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level)))
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_writer(std::io::stderr),
        )
        .init();

    // Output format precedence: --output > GSHEET_OUTPUT > config file > table.
    if matches.value_source("output") == Some(ValueSource::DefaultValue) {
        if let Ok(config) = AppConfig::load(cli.config.as_ref()) {
            cli.output = config.output.format;
        }
    }
    cli::output::init(cli.output, cli.quiet);

    if let Err(err) = run(&cli).await {
        if cli.output == OutputFormat::Json {
            eprintln!("{}", err.to_json());
        } else {
            eprintln!("Error: {}", err);
            if let Some(hint) = err.hint() {
                eprintln!("Hint: {}", hint);
            }
        }
        std::process::exit(err.exit_code());
    }
}

async fn run(cli: &Cli) -> error::Result<()> {
    match &cli.command {
        cli::args::Commands::Auth(args) => commands::auth::execute(args.clone(), cli).await,
        cli::args::Commands::Sheet(args) => commands::sheet::execute(args.clone(), cli).await,
        cli::args::Commands::Cell(args) => commands::cell::execute(args.clone(), cli).await,
        cli::args::Commands::Range(args) => commands::range::execute(args.clone(), cli).await,
        cli::args::Commands::Format(args) => commands::format::execute(args.clone(), cli).await,
        cli::args::Commands::Chart(args) => commands::chart::execute(args.clone(), cli).await,
        cli::args::Commands::Pivot(args) => commands::pivot::execute(args.clone(), cli).await,
        cli::args::Commands::Script(args) => commands::script::execute(args.clone(), cli).await,
        cli::args::Commands::Cache(args) => commands::cache::execute(args.clone(), cli).await,
        cli::args::Commands::Config(args) => commands::config::execute(args.clone(), cli).await,
        cli::args::Commands::Mcp(args) => mcp::server::run(args.clone(), cli).await,
        cli::args::Commands::Completions(args) => commands::completions::execute(args.clone()),
    }
}
