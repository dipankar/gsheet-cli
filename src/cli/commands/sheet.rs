//! Sheet/tab operations

use crate::api::types::Color;
use crate::cli::args::{Cli, SheetArgs, SheetCommands};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::{format_sheets_table, print_success};
use crate::config::{AppConfig, OutputFormat};
use crate::error::{Error, Result};

pub async fn execute(args: SheetArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        SheetCommands::List => {
            list(&client, &spreadsheet_id, cli.output).await?;
        }
        SheetCommands::Create { name, index } => {
            create(&client, &spreadsheet_id, &name, index).await?;
        }
        SheetCommands::Delete { name, force } => {
            delete(&client, &spreadsheet_id, &name, force).await?;
        }
        SheetCommands::Rename { old_name, new_name } => {
            rename(&client, &spreadsheet_id, &old_name, &new_name).await?;
        }
        SheetCommands::Info { name } => {
            info(&client, &spreadsheet_id, name.as_deref(), cli.output).await?;
        }
        SheetCommands::Duplicate { source, new_name } => {
            duplicate(&client, &spreadsheet_id, &source, &new_name).await?;
        }
        SheetCommands::Freeze {
            sheet,
            rows,
            columns,
        } => {
            freeze(&client, &spreadsheet_id, &sheet, rows, columns).await?;
        }
        SheetCommands::Unfreeze { sheet } => {
            unfreeze(&client, &spreadsheet_id, &sheet).await?;
        }
        SheetCommands::ColumnWidth {
            sheet,
            column,
            width,
        } => {
            column_width(&client, &spreadsheet_id, &sheet, &column, width).await?;
        }
        SheetCommands::RowHeight { sheet, row, height } => {
            row_height(&client, &spreadsheet_id, &sheet, &row, height).await?;
        }
        SheetCommands::AutoResize {
            sheet,
            columns,
            rows,
        } => {
            auto_resize(&client, &spreadsheet_id, &sheet, columns, rows).await?;
        }
        SheetCommands::Hide {
            sheet,
            rows,
            columns,
        } => {
            hide(&client, &spreadsheet_id, &sheet, rows, columns).await?;
        }
        SheetCommands::Show {
            sheet,
            rows,
            columns,
        } => {
            show(&client, &spreadsheet_id, &sheet, rows, columns).await?;
        }
        SheetCommands::Clear {
            name,
            format_only,
            values_only,
        } => {
            clear(&client, &spreadsheet_id, &name, format_only, values_only).await?;
        }
        SheetCommands::TabColor { name, color } => {
            tab_color(&client, &spreadsheet_id, &name, &color).await?;
        }
        SheetCommands::Protect {
            name,
            description,
            warning_only,
        } => {
            protect(&client, &spreadsheet_id, &name, description, warning_only).await?;
        }
        SheetCommands::Resize {
            name,
            rows,
            columns,
        } => {
            resize(&client, &spreadsheet_id, &name, rows, columns).await?;
        }
    }

    Ok(())
}

async fn list(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    output: OutputFormat,
) -> Result<()> {
    let sheets = client.list_sheets(spreadsheet_id).await?;

    match output {
        OutputFormat::Table => {
            println!("{}", format_sheets_table(&sheets));
        }
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&sheets)?);
        }
        OutputFormat::Csv => {
            println!("id,title,index,type,rows,columns");
            for sheet in sheets {
                println!(
                    "{},{},{},{},{},{}",
                    sheet.id,
                    sheet.title,
                    sheet.index,
                    sheet.sheet_type,
                    sheet.row_count,
                    sheet.column_count
                );
            }
        }
    }

    Ok(())
}

async fn create(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    name: &str,
    index: Option<i32>,
) -> Result<()> {
    let sheet = client.create_sheet(spreadsheet_id, name, index).await?;
    print_success(&format!(
        "Created sheet '{}' with ID {}",
        sheet.title, sheet.id
    ));
    Ok(())
}

async fn delete(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    name: &str,
    force: bool,
) -> Result<()> {
    if !force {
        use std::io::{IsTerminal, Write};
        if !std::io::stdin().is_terminal() {
            return Err(Error::Usage(format!(
                "refusing to delete sheet '{}' without confirmation; pass --yes (or --force) when not running interactively",
                name
            )));
        }
        eprint!("Are you sure you want to delete sheet '{}'? (y/N): ", name);
        std::io::stderr().flush()?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if !input.trim().eq_ignore_ascii_case("y") {
            eprintln!("Cancelled");
            return Ok(());
        }
    }

    client.delete_sheet_by_name(spreadsheet_id, name).await?;
    print_success(&format!("Deleted sheet '{}'", name));
    Ok(())
}

async fn rename(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    old_name: &str,
    new_name: &str,
) -> Result<()> {
    client
        .rename_sheet_by_name(spreadsheet_id, old_name, new_name)
        .await?;
    print_success(&format!("Renamed sheet '{}' to '{}'", old_name, new_name));
    Ok(())
}

async fn info(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    name: Option<&str>,
    output: OutputFormat,
) -> Result<()> {
    let sheet = match name {
        Some(n) => client.get_sheet_by_name(spreadsheet_id, n).await?,
        None => {
            let sheets = client.list_sheets(spreadsheet_id).await?;
            sheets.into_iter().next().ok_or_else(|| {
                crate::error::Error::SheetNotFound("(spreadsheet has no sheets)".into())
            })?
        }
    };

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&sheet)?);
        }
        _ => {
            println!("Sheet Information:");
            println!("  ID: {}", sheet.id);
            println!("  Title: {}", sheet.title);
            println!("  Index: {}", sheet.index);
            println!("  Type: {}", sheet.sheet_type);
            println!("  Rows: {}", sheet.row_count);
            println!("  Columns: {}", sheet.column_count);
            println!("  Frozen Rows: {}", sheet.frozen_row_count);
            println!("  Frozen Columns: {}", sheet.frozen_column_count);
        }
    }

    Ok(())
}

async fn duplicate(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    source: &str,
    new_name: &str,
) -> Result<()> {
    let source_sheet = client.get_sheet_by_name(spreadsheet_id, source).await?;
    let new_sheet = client
        .duplicate_sheet(spreadsheet_id, source_sheet.id, new_name, None)
        .await?;
    print_success(&format!(
        "Duplicated sheet '{}' to '{}' (ID: {})",
        source, new_sheet.title, new_sheet.id
    ));
    Ok(())
}

async fn freeze(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    rows: Option<i32>,
    columns: Option<i32>,
) -> Result<()> {
    if rows.is_none() && columns.is_none() {
        return Err(Error::Usage(
            "At least one of --rows or --columns must be specified".into(),
        ));
    }

    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    client
        .freeze_cells(spreadsheet_id, sheet.id, rows, columns)
        .await?;

    let mut desc = Vec::new();
    if let Some(r) = rows {
        desc.push(format!("{} rows", r));
    }
    if let Some(c) = columns {
        desc.push(format!("{} columns", c));
    }

    print_success(&format!(
        "Froze {} in sheet '{}'",
        desc.join(" and "),
        sheet_name
    ));
    Ok(())
}

async fn unfreeze(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    client
        .freeze_cells(spreadsheet_id, sheet.id, Some(0), Some(0))
        .await?;
    print_success(&format!(
        "Unfroze all rows and columns in sheet '{}'",
        sheet_name
    ));
    Ok(())
}

async fn column_width(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    column: &str,
    width: i32,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let (start_col, end_col) = parse_column_range(column)?;

    client
        .set_column_width(spreadsheet_id, sheet.id, start_col, end_col, width)
        .await?;

    print_success(&format!(
        "Set column width to {}px for {} in sheet '{}'",
        width, column, sheet_name
    ));
    Ok(())
}

async fn row_height(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    row: &str,
    height: i32,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let (start_row, end_row) = parse_row_range(row)?;

    client
        .set_row_height(spreadsheet_id, sheet.id, start_row, end_row, height)
        .await?;

    print_success(&format!(
        "Set row height to {}px for {} in sheet '{}'",
        height, row, sheet_name
    ));
    Ok(())
}

async fn auto_resize(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    columns: Option<String>,
    rows: Option<String>,
) -> Result<()> {
    if columns.is_none() && rows.is_none() {
        return Err(Error::Usage(
            "At least one of --columns or --rows must be specified".into(),
        ));
    }

    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let mut resized = Vec::new();

    if let Some(cols) = columns {
        let (start_col, end_col) = if cols.to_lowercase() == "all" {
            (0, sheet.column_count)
        } else {
            parse_column_range(&cols)?
        };
        client
            .auto_resize_columns(spreadsheet_id, sheet.id, start_col, end_col)
            .await?;
        resized.push(format!("columns {}", cols));
    }

    if let Some(rws) = rows {
        let (start_row, end_row) = if rws.to_lowercase() == "all" {
            (0, sheet.row_count)
        } else {
            parse_row_range(&rws)?
        };
        client
            .auto_resize_rows(spreadsheet_id, sheet.id, start_row, end_row)
            .await?;
        resized.push(format!("rows {}", rws));
    }

    print_success(&format!(
        "Auto-resized {} in sheet '{}'",
        resized.join(" and "),
        sheet_name
    ));
    Ok(())
}

async fn hide(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    rows: Option<String>,
    columns: Option<String>,
) -> Result<()> {
    if rows.is_none() && columns.is_none() {
        return Err(Error::Usage(
            "At least one of --rows or --columns must be specified".into(),
        ));
    }

    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let mut hidden = Vec::new();

    if let Some(rws) = rows {
        let (start_row, end_row) = parse_row_range(&rws)?;
        client
            .hide_rows(spreadsheet_id, sheet.id, start_row, end_row)
            .await?;
        hidden.push(format!("rows {}", rws));
    }

    if let Some(cols) = columns {
        let (start_col, end_col) = parse_column_range(&cols)?;
        client
            .hide_columns(spreadsheet_id, sheet.id, start_col, end_col)
            .await?;
        hidden.push(format!("columns {}", cols));
    }

    print_success(&format!(
        "Hidden {} in sheet '{}'",
        hidden.join(" and "),
        sheet_name
    ));
    Ok(())
}

async fn show(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    rows: Option<String>,
    columns: Option<String>,
) -> Result<()> {
    if rows.is_none() && columns.is_none() {
        return Err(Error::Usage(
            "At least one of --rows or --columns must be specified".into(),
        ));
    }

    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let mut shown = Vec::new();

    if let Some(rws) = rows {
        let (start_row, end_row) = parse_row_range(&rws)?;
        client
            .show_rows(spreadsheet_id, sheet.id, start_row, end_row)
            .await?;
        shown.push(format!("rows {}", rws));
    }

    if let Some(cols) = columns {
        let (start_col, end_col) = parse_column_range(&cols)?;
        client
            .show_columns(spreadsheet_id, sheet.id, start_col, end_col)
            .await?;
        shown.push(format!("columns {}", cols));
    }

    print_success(&format!(
        "Unhidden {} in sheet '{}'",
        shown.join(" and "),
        sheet_name
    ));
    Ok(())
}

async fn clear(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    format_only: bool,
    values_only: bool,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    client
        .clear_sheet(spreadsheet_id, sheet.id, format_only, values_only)
        .await?;

    let what = if format_only {
        "formatting"
    } else if values_only {
        "values"
    } else {
        "all contents"
    };

    print_success(&format!("Cleared {} in sheet '{}'", what, sheet_name));
    Ok(())
}

async fn tab_color(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    color: &str,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let parsed_color =
        Color::from_hex(color).ok_or_else(|| Error::InvalidColor(color.to_string()))?;

    client
        .set_tab_color(spreadsheet_id, sheet.id, parsed_color)
        .await?;

    print_success(&format!(
        "Set tab color to {} for sheet '{}'",
        color, sheet_name
    ));
    Ok(())
}

async fn protect(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    description: Option<String>,
    warning_only: bool,
) -> Result<()> {
    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    let protection_id = client
        .protect_sheet(spreadsheet_id, sheet.id, description, warning_only)
        .await?;

    let mode = if warning_only {
        "warning-only"
    } else {
        "locked"
    };

    print_success(&format!(
        "Protected sheet '{}' ({} mode, ID: {})",
        sheet_name, mode, protection_id
    ));
    Ok(())
}

async fn resize(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: &str,
    rows: Option<i32>,
    columns: Option<i32>,
) -> Result<()> {
    if rows.is_none() && columns.is_none() {
        return Err(Error::Usage(
            "At least one of --rows or --columns must be specified".into(),
        ));
    }

    let sheet = client.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
    client
        .resize_sheet(spreadsheet_id, sheet.id, rows, columns)
        .await?;

    let mut desc = Vec::new();
    if let Some(r) = rows {
        desc.push(format!("{} rows", r));
    }
    if let Some(c) = columns {
        desc.push(format!("{} columns", c));
    }

    print_success(&format!(
        "Resized sheet '{}' to {}",
        sheet_name,
        desc.join(" x ")
    ));
    Ok(())
}

/// Parse a column range like "A", "A:C", or "B:D" into start and end indices
fn parse_column_range(s: &str) -> Result<(i32, i32)> {
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        1 => {
            let col = column_letter_to_index(parts[0])?;
            Ok((col, col + 1))
        }
        2 => {
            let start = column_letter_to_index(parts[0])?;
            let end = column_letter_to_index(parts[1])?;
            Ok((start, end + 1))
        }
        _ => Err(Error::Usage(format!("Invalid column range: {}", s))),
    }
}

/// Parse a row range like "1", "1:5", or "2:10" into start and end indices (0-based)
fn parse_row_range(s: &str) -> Result<(i32, i32)> {
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        1 => {
            let row: i32 = parts[0]
                .parse()
                .map_err(|_| Error::Usage(format!("Invalid row number: {}", parts[0])))?;
            Ok((row - 1, row)) // Convert to 0-based
        }
        2 => {
            let start: i32 = parts[0]
                .parse()
                .map_err(|_| Error::Usage(format!("Invalid row number: {}", parts[0])))?;
            let end: i32 = parts[1]
                .parse()
                .map_err(|_| Error::Usage(format!("Invalid row number: {}", parts[1])))?;
            Ok((start - 1, end)) // Convert to 0-based
        }
        _ => Err(Error::Usage(format!("Invalid row range: {}", s))),
    }
}

/// Convert column letter(s) to 0-based index (A=0, B=1, ..., Z=25, AA=26, etc.)
fn column_letter_to_index(col: &str) -> Result<i32> {
    let col = col.to_uppercase();
    let mut result = 0i32;

    for c in col.chars() {
        if !c.is_ascii_alphabetic() {
            return Err(Error::Usage(format!("Invalid column letter: {}", col)));
        }
        result = result * 26 + (c as i32 - 'A' as i32 + 1);
    }

    Ok(result - 1) // Convert to 0-based
}
