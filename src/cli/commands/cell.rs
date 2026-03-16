//! Cell operations

use crate::cli::args::{CellArgs, CellCommands, Cli};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::{print_error, print_success};
use crate::config::{AppConfig, OutputFormat};
use crate::error::Result;

pub async fn execute(args: CellArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        CellCommands::Get { cell } => {
            get(&client, &spreadsheet_id, &cell, cli.output).await?;
        }
        CellCommands::Set { cell, value } => {
            set(&client, &spreadsheet_id, &cell, &value).await?;
        }
        CellCommands::Clear { cell } => {
            clear(&client, &spreadsheet_id, &cell).await?;
        }
        CellCommands::Append { sheet, values } => {
            append(&client, &spreadsheet_id, &sheet, values).await?;
        }
    }

    Ok(())
}

async fn get(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    cell: &str,
    output: OutputFormat,
) -> Result<()> {
    let value = client.get_cell(spreadsheet_id, cell).await?;

    match output {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&value.unwrap_or(serde_json::Value::Null))?
            );
        }
        _ => {
            match value {
                Some(v) => {
                    match v {
                        serde_json::Value::String(s) => println!("{}", s),
                        other => println!("{}", other),
                    }
                }
                None => println!("(empty)"),
            }
        }
    }

    Ok(())
}

async fn set(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    cell: &str,
    value: &str,
) -> Result<()> {
    // Try to parse as JSON, otherwise use as string
    let json_value = serde_json::from_str(value).unwrap_or(serde_json::Value::String(value.to_string()));

    client.set_cell(spreadsheet_id, cell, json_value).await?;
    print_success(&format!("Set {} = {}", cell, value));
    Ok(())
}

async fn clear(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    cell: &str,
) -> Result<()> {
    client.clear_values(spreadsheet_id, cell).await?;
    print_success(&format!("Cleared {}", cell));
    Ok(())
}

async fn append(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet: &str,
    values: Vec<String>,
) -> Result<()> {
    let row: Vec<serde_json::Value> = values
        .into_iter()
        .map(|v| {
            serde_json::from_str(&v).unwrap_or(serde_json::Value::String(v))
        })
        .collect();

    let result = client
        .append_values(spreadsheet_id, sheet, vec![row])
        .await?;

    print_success(&format!(
        "Appended {} cells at {}",
        result.updated_cells,
        result.table_range.unwrap_or_default()
    ));

    Ok(())
}
