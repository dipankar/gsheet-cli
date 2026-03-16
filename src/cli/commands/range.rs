//! Range operations

use crate::api::cells::{parse_csv_to_values, values_to_csv};
use crate::cli::args::{Cli, RangeArgs, RangeCommands};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::{format_values_csv, format_values_table, print_success};
use crate::config::{AppConfig, OutputFormat};
use crate::error::Result;
use std::fs;

pub async fn execute(args: RangeArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        RangeCommands::Get { range } => {
            get(&client, &spreadsheet_id, &range, cli.output).await?;
        }
        RangeCommands::Set { range, file, json } => {
            set(&client, &spreadsheet_id, &range, file, json).await?;
        }
        RangeCommands::Clear { range } => {
            clear(&client, &spreadsheet_id, &range).await?;
        }
        RangeCommands::Find { range, pattern } => {
            find(&client, &spreadsheet_id, &range, &pattern, cli.output).await?;
        }
    }

    Ok(())
}

async fn get(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    output: OutputFormat,
) -> Result<()> {
    let values = client.get_values(spreadsheet_id, range).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&values.values)?);
        }
        OutputFormat::Csv => {
            if let Some(rows) = &values.values {
                let string_rows: Vec<Vec<String>> = rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|v| match v {
                                serde_json::Value::String(s) => s.clone(),
                                other => other.to_string(),
                            })
                            .collect()
                    })
                    .collect();
                println!("{}", format_values_csv(&string_rows));
            }
        }
        OutputFormat::Table => {
            if let Some(rows) = &values.values {
                let string_rows: Vec<Vec<String>> = rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|v| match v {
                                serde_json::Value::String(s) => s.clone(),
                                other => other.to_string(),
                            })
                            .collect()
                    })
                    .collect();
                println!("{}", format_values_table(&string_rows, None));
            }
        }
    }

    Ok(())
}

async fn set(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    file: Option<std::path::PathBuf>,
    json: Option<String>,
) -> Result<()> {
    let values: Vec<Vec<serde_json::Value>> = if let Some(file_path) = file {
        let content = fs::read_to_string(&file_path)?;
        parse_csv_to_values(&content)?
    } else if let Some(json_str) = json {
        serde_json::from_str(&json_str)?
    } else {
        return Err(crate::error::Error::Other(
            "Either --file or --json must be provided".into(),
        ));
    };

    let result = client.update_values(spreadsheet_id, range, values).await?;

    print_success(&format!(
        "Updated {} cells in {}",
        result.updated_cells,
        result.updated_range.unwrap_or_else(|| range.to_string())
    ));

    Ok(())
}

async fn clear(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
) -> Result<()> {
    let cleared = client.clear_values(spreadsheet_id, range).await?;
    print_success(&format!("Cleared {}", cleared));
    Ok(())
}

async fn find(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    pattern: &str,
    output: OutputFormat,
) -> Result<()> {
    let matches = client.find_cells(spreadsheet_id, range, pattern).await?;

    match output {
        OutputFormat::Json => {
            let json_matches: Vec<_> = matches
                .iter()
                .map(|m| {
                    serde_json::json!({
                        "cell": m.cell_ref(),
                        "row": m.row,
                        "column": m.col_letter,
                        "value": m.value
                    })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&json_matches)?);
        }
        _ => {
            if matches.is_empty() {
                println!("No matches found");
            } else {
                println!("Found {} matches:", matches.len());
                for m in matches {
                    println!("  {}: {}", m.cell_ref(), m.value);
                }
            }
        }
    }

    Ok(())
}
