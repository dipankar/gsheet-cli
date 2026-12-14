//! Pivot table commands

use crate::api::pivot::{
    PivotFilterConfig, PivotGroupConfig, PivotTableConfig, PivotValueConfig, SummarizeFunction,
};
use crate::cli::args::{Cli, PivotArgs, PivotCommands};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::print_success;
use crate::config::{AppConfig, OutputFormat};
use crate::error::Result;

pub async fn execute(args: PivotArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        PivotCommands::List => {
            list(&client, &spreadsheet_id, cli.output).await?;
        }
        PivotCommands::Get { location } => {
            get(&client, &spreadsheet_id, &location, cli.output).await?;
        }
        PivotCommands::Create {
            source,
            anchor,
            rows,
            columns,
            values,
            filters,
            from_json,
        } => {
            if let Some(json_path) = from_json {
                create_from_json(&client, &spreadsheet_id, &json_path).await?;
            } else {
                create(
                    &client,
                    &spreadsheet_id,
                    &source,
                    &anchor,
                    rows,
                    columns,
                    &values,
                    filters,
                )
                .await?;
            }
        }
        PivotCommands::Update {
            location,
            rows,
            columns,
            values,
            from_json,
        } => {
            update(
                &client,
                &spreadsheet_id,
                &location,
                rows,
                columns,
                values,
                from_json,
            )
            .await?;
        }
        PivotCommands::Delete { location } => {
            delete(&client, &spreadsheet_id, &location).await?;
        }
        PivotCommands::Refresh { location } => {
            refresh(&client, &spreadsheet_id, &location).await?;
        }
    }

    Ok(())
}

async fn list(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    output: OutputFormat,
) -> Result<()> {
    let pivot_tables = client.list_pivot_tables(spreadsheet_id).await?;

    match output {
        OutputFormat::Json => {
            let json_pivots: Vec<_> = pivot_tables
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "location": p.location,
                        "source_range": p.source_range,
                        "rows": p.rows.iter().map(|r| {
                            serde_json::json!({
                                "column": r.source_column,
                                "label": r.label,
                                "sort_order": r.sort_order
                            })
                        }).collect::<Vec<_>>(),
                        "columns": p.columns.iter().map(|c| {
                            serde_json::json!({
                                "column": c.source_column,
                                "label": c.label,
                                "sort_order": c.sort_order
                            })
                        }).collect::<Vec<_>>(),
                        "values": p.values.iter().map(|v| {
                            serde_json::json!({
                                "column": v.source_column,
                                "formula": v.formula,
                                "function": v.summarize_function,
                                "name": v.name
                            })
                        }).collect::<Vec<_>>()
                    })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&json_pivots)?);
        }
        _ => {
            if pivot_tables.is_empty() {
                println!("No pivot tables found");
            } else {
                println!(
                    "{:<30} {:<40} {:<15} {:<15} {:<15}",
                    "LOCATION", "SOURCE", "ROWS", "COLUMNS", "VALUES"
                );
                println!("{}", "-".repeat(115));
                for p in &pivot_tables {
                    println!(
                        "{:<30} {:<40} {:<15} {:<15} {:<15}",
                        p.location,
                        p.source_range,
                        format!("{} group(s)", p.rows.len()),
                        format!("{} group(s)", p.columns.len()),
                        format!("{} value(s)", p.values.len())
                    );
                }
                println!();
                println!("Total pivot tables: {}", pivot_tables.len());
            }
        }
    }

    Ok(())
}

async fn get(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    location: &str,
    output: OutputFormat,
) -> Result<()> {
    let pivot_tables = client.list_pivot_tables(spreadsheet_id).await?;

    // Find the pivot table at the specified location
    let pivot = pivot_tables
        .iter()
        .find(|p| p.location.to_lowercase() == location.to_lowercase())
        .ok_or_else(|| {
            crate::error::Error::PivotTable(format!("Pivot table not found at: {}", location))
        })?;

    match output {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "location": pivot.location,
                    "source_range": pivot.source_range,
                    "rows": pivot.rows.iter().map(|r| {
                        serde_json::json!({
                            "column": r.source_column,
                            "label": r.label,
                            "sort_order": r.sort_order
                        })
                    }).collect::<Vec<_>>(),
                    "columns": pivot.columns.iter().map(|c| {
                        serde_json::json!({
                            "column": c.source_column,
                            "label": c.label,
                            "sort_order": c.sort_order
                        })
                    }).collect::<Vec<_>>(),
                    "values": pivot.values.iter().map(|v| {
                        serde_json::json!({
                            "column": v.source_column,
                            "formula": v.formula,
                            "function": v.summarize_function,
                            "name": v.name
                        })
                    }).collect::<Vec<_>>()
                }))?
            );
        }
        _ => {
            println!("Pivot Table at {}:", pivot.location);
            println!();
            println!("Source Range: {}", pivot.source_range);
            println!();

            if !pivot.rows.is_empty() {
                println!("Row Groups:");
                for (i, row) in pivot.rows.iter().enumerate() {
                    println!(
                        "  {}. Column {} {} {}",
                        i + 1,
                        row.source_column,
                        row.label
                            .as_deref()
                            .map(|l| format!("({})", l))
                            .unwrap_or_default(),
                        row.sort_order.as_deref().unwrap_or("")
                    );
                }
                println!();
            }

            if !pivot.columns.is_empty() {
                println!("Column Groups:");
                for (i, col) in pivot.columns.iter().enumerate() {
                    println!(
                        "  {}. Column {} {} {}",
                        i + 1,
                        col.source_column,
                        col.label
                            .as_deref()
                            .map(|l| format!("({})", l))
                            .unwrap_or_default(),
                        col.sort_order.as_deref().unwrap_or("")
                    );
                }
                println!();
            }

            if !pivot.values.is_empty() {
                println!("Values:");
                for (i, val) in pivot.values.iter().enumerate() {
                    let source = val
                        .source_column
                        .map(|c| format!("Column {}", c))
                        .or_else(|| val.formula.clone())
                        .unwrap_or_else(|| "-".to_string());
                    println!(
                        "  {}. {} of {} {}",
                        i + 1,
                        val.summarize_function,
                        source,
                        val.name
                            .as_deref()
                            .map(|n| format!("as \"{}\"", n))
                            .unwrap_or_default()
                    );
                }
            }
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn create(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    source: &str,
    anchor: &str,
    rows: Option<String>,
    columns: Option<String>,
    values: &str,
    filters: Option<String>,
) -> Result<()> {
    // Parse row groups (e.g., "0,1")
    let row_groups = parse_group_offsets(rows.as_deref());

    // Parse column groups
    let column_groups = parse_group_offsets(columns.as_deref());

    // Parse value specifications (e.g., "2:SUM,3:AVERAGE")
    let value_configs = parse_value_specs(values)?;

    // Parse filter specifications (e.g., "4:Active,Pending")
    let filter_configs = parse_filter_specs(filters.as_deref());

    let config = PivotTableConfig {
        source_range: source.to_string(),
        anchor_cell: anchor.to_string(),
        rows: row_groups,
        columns: column_groups,
        values: value_configs,
        filters: filter_configs,
        value_layout: None,
    };

    let location = client.create_pivot_table(spreadsheet_id, config).await?;

    print_success(&format!("Created pivot table at {}", location));
    Ok(())
}

async fn create_from_json(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    json_path: &std::path::Path,
) -> Result<()> {
    let content = std::fs::read_to_string(json_path)?;
    let config: PivotTableConfig = serde_json::from_str(&content)?;

    let location = client.create_pivot_table(spreadsheet_id, config).await?;

    print_success(&format!("Created pivot table at {}", location));
    Ok(())
}

async fn update(
    _client: &crate::api::SheetsClient,
    _spreadsheet_id: &str,
    location: &str,
    _rows: Option<String>,
    _columns: Option<String>,
    _values: Option<String>,
    _from_json: Option<std::path::PathBuf>,
) -> Result<()> {
    // Pivot table update requires deleting and recreating
    // This is a limitation of the Google Sheets API
    println!(
        "Pivot table update at {} is not fully implemented.",
        location
    );
    println!("To update a pivot table:");
    println!(
        "  1. Use 'gsheet pivot get {}' to see current config",
        location
    );
    println!("  2. Use 'gsheet pivot delete {}' to remove it", location);
    println!("  3. Use 'gsheet pivot create' with new parameters");
    Ok(())
}

async fn delete(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    location: &str,
) -> Result<()> {
    client.delete_pivot_table(spreadsheet_id, location).await?;
    print_success(&format!("Deleted pivot table at {}", location));
    Ok(())
}

async fn refresh(
    _client: &crate::api::SheetsClient,
    _spreadsheet_id: &str,
    location: &str,
) -> Result<()> {
    // Pivot tables automatically refresh when source data changes
    // This is a no-op but provides user feedback
    println!("Pivot tables automatically refresh when source data changes.");
    println!("The pivot table at {} will reflect current data.", location);
    print_success("Refresh complete");
    Ok(())
}

/// Parse group offsets from a comma-separated string (e.g., "0,1")
fn parse_group_offsets(input: Option<&str>) -> Vec<PivotGroupConfig> {
    input
        .map(|s| {
            s.split(',')
                .filter_map(|part| {
                    part.trim()
                        .parse::<i32>()
                        .ok()
                        .map(|offset| PivotGroupConfig {
                            source_column_offset: offset,
                            sort_order: None,
                            show_totals: Some(true),
                            group_rule: None,
                            label: None,
                        })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Parse value specifications (e.g., "2:SUM,3:AVERAGE")
fn parse_value_specs(input: &str) -> Result<Vec<PivotValueConfig>> {
    input
        .split(',')
        .map(|part| {
            let parts: Vec<&str> = part.trim().split(':').collect();
            if parts.len() != 2 {
                return Err(crate::error::Error::Usage(format!(
                    "Invalid value spec: {}. Expected format: column:FUNCTION",
                    part
                )));
            }

            let column: i32 = parts[0].parse().map_err(|_| {
                crate::error::Error::Usage(format!("Invalid column number: {}", parts[0]))
            })?;

            let function: SummarizeFunction = parts[1].parse()?;

            Ok(PivotValueConfig {
                source_column_offset: Some(column),
                formula: None,
                summarize_function: function,
                calculated_display_type: None,
                name: None,
            })
        })
        .collect()
}

/// Parse filter specifications (e.g., "4:Active,Pending;5:Complete")
fn parse_filter_specs(input: Option<&str>) -> Vec<PivotFilterConfig> {
    input
        .map(|s| {
            s.split(';')
                .filter_map(|part| {
                    let parts: Vec<&str> = part.trim().split(':').collect();
                    if parts.len() != 2 {
                        return None;
                    }

                    let column: i32 = parts[0].parse().ok()?;
                    let values: Vec<String> =
                        parts[1].split(',').map(|v| v.trim().to_string()).collect();

                    Some(PivotFilterConfig {
                        source_column_offset: column,
                        visible_values: Some(values),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
