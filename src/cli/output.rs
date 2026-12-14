//! Output formatters for CLI display

use crate::config::OutputFormat;
use comfy_table::{Cell, ContentArrangement, Table};
use serde::Serialize;

/// Format data for output based on the selected format
#[allow(dead_code)]
pub fn format_output<T: Serialize>(data: &T, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(data).unwrap_or_default(),
        OutputFormat::Csv => {
            // For CSV, we need to handle this case by case
            serde_json::to_string(data).unwrap_or_default()
        }
        OutputFormat::Table => {
            // Table formatting is handled by specific functions
            serde_json::to_string_pretty(data).unwrap_or_default()
        }
    }
}

/// Format a 2D grid of values as a table
pub fn format_values_table(values: &[Vec<String>], headers: Option<&[String]>) -> String {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);

    if let Some(hdrs) = headers {
        table.set_header(hdrs.iter().map(Cell::new));
    }

    for row in values {
        table.add_row(row.iter().map(Cell::new));
    }

    table.to_string()
}

/// Format a 2D grid of values as CSV
pub fn format_values_csv(values: &[Vec<String>]) -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());

    for row in values {
        let _ = writer.write_record(row);
    }

    String::from_utf8(writer.into_inner().unwrap_or_default()).unwrap_or_default()
}

/// Format a 2D grid of values as JSON
#[allow(dead_code)]
pub fn format_values_json(values: &[Vec<serde_json::Value>]) -> String {
    serde_json::to_string_pretty(values).unwrap_or_default()
}

/// Format sheet list as a table
pub fn format_sheets_table(sheets: &[crate::api::SheetInfo]) -> String {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec!["ID", "Title", "Index", "Type", "Rows", "Columns"]);

    for sheet in sheets {
        table.add_row(vec![
            Cell::new(sheet.id),
            Cell::new(&sheet.title),
            Cell::new(sheet.index),
            Cell::new(&sheet.sheet_type),
            Cell::new(sheet.row_count),
            Cell::new(sheet.column_count),
        ]);
    }

    table.to_string()
}

/// Format spreadsheet info as a table
#[allow(dead_code)]
pub fn format_spreadsheet_info(info: &crate::api::SpreadsheetInfo) -> String {
    let mut output = String::new();

    output.push_str(&format!("Spreadsheet: {}\n", info.title));
    output.push_str(&format!("ID: {}\n", info.id));

    if let Some(locale) = &info.locale {
        output.push_str(&format!("Locale: {}\n", locale));
    }
    if let Some(tz) = &info.time_zone {
        output.push_str(&format!("Time Zone: {}\n", tz));
    }

    output.push_str(&format!("\nSheets ({}):\n", info.sheets.len()));
    output.push_str(&format_sheets_table(&info.sheets));

    output
}

/// Format charts as a table
pub fn format_charts_table(charts: &[crate::api::ChartInfo]) -> String {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec!["ID", "Title", "Type", "Sheet"]);

    for chart in charts {
        table.add_row(vec![
            Cell::new(chart.chart_id),
            Cell::new(chart.title.as_deref().unwrap_or("-")),
            Cell::new(chart.chart_type.as_deref().unwrap_or("-")),
            Cell::new(&chart.sheet_name),
        ]);
    }

    table.to_string()
}

/// Format cache statistics
pub fn format_cache_stats(stats: &crate::cache::CacheStats) -> String {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec!["Metric", "Value"]);

    table.add_row(vec![
        Cell::new("Spreadsheets"),
        Cell::new(stats.spreadsheet_count),
    ]);
    table.add_row(vec![Cell::new("Sheets"), Cell::new(stats.sheet_count)]);
    table.add_row(vec![Cell::new("Cells"), Cell::new(stats.cell_count)]);
    table.add_row(vec![
        Cell::new("Dirty Cells"),
        Cell::new(stats.dirty_cell_count),
    ]);

    table.to_string()
}

/// Format sync result
pub fn format_sync_result(result: &crate::cache::SyncResult) -> String {
    let mut output = String::new();

    output.push_str(&format!("Status: {}\n", result.status));
    output.push_str(&format!("Cells synced: {}\n", result.cells_synced));
    output.push_str(&format!("Sheets synced: {}\n", result.sheets_synced));
    output.push_str(&format!("Duration: {}ms\n", result.duration_ms));

    if let Some(err) = &result.error {
        output.push_str(&format!("Error: {}\n", err));
    }

    output
}

/// Format auth status
pub fn format_auth_status(status: &crate::auth::CredentialStatus) -> String {
    let mut output = String::new();

    if status.is_authenticated {
        output.push_str("Status: Authenticated\n");
    } else {
        output.push_str("Status: Not authenticated\n");
    }

    if let Some(method) = &status.method {
        output.push_str(&format!("Method: {:?}\n", method));
    }

    if let Some(email) = &status.service_account_email {
        output.push_str(&format!("Service Account: {}\n", email));
    }

    if let Some(path) = &status.token_path {
        output.push_str(&format!("Token Path: {}\n", path.display()));
    }

    output
}

/// Print an error message
pub fn print_error(msg: &str) {
    eprintln!("Error: {}", msg);
}

static OUTPUT: std::sync::OnceLock<(OutputFormat, bool)> = std::sync::OnceLock::new();

/// Record the resolved output format and `--quiet` flag (called once from main).
pub fn init(format: OutputFormat, quiet: bool) {
    let _ = OUTPUT.set((format, quiet));
}

fn current() -> (OutputFormat, bool) {
    OUTPUT
        .get()
        .copied()
        .unwrap_or((OutputFormat::Table, false))
}

/// The JSON line printed for a successful mutating command in JSON mode.
pub fn success_json(msg: &str) -> serde_json::Value {
    serde_json::json!({ "status": "ok", "message": msg })
}

/// Print a success message.
///
/// In JSON mode this prints `{"status":"ok","message":"..."}` so stdout stays
/// machine-readable; with `--quiet` in table/CSV mode nothing is printed.
pub fn print_success(msg: &str) {
    match current() {
        (OutputFormat::Json, _) => println!("{}", success_json(msg)),
        (_, true) => {}
        _ => println!("{}", msg),
    }
}

/// Print progress/status chatter. Goes to stderr so stdout carries only results.
pub fn print_progress(msg: &str) {
    if !current().1 {
        eprintln!("{}", msg);
    }
}

/// Print a warning message
#[allow(dead_code)]
pub fn print_warning(msg: &str) {
    eprintln!("Warning: {}", msg);
}
