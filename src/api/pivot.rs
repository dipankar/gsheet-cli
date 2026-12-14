//! Pivot table operations
//!
//! This module provides functionality for creating, updating, and managing pivot tables.

use crate::error::{Error, Result};
use google_sheets4::api::{
    CellData, GridRange, PivotGroup, PivotTable, PivotValue, Request, UpdateCellsRequest,
};
use serde::{Deserialize, Serialize};

use super::client::SheetsClient;
use super::types::Range;

/// Pivot table configuration for creating/updating pivot tables
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotTableConfig {
    /// Source data range (e.g., "Sheet1!A1:E100")
    pub source_range: String,
    /// Anchor cell where the pivot table will be placed (e.g., "PivotSheet!A1")
    pub anchor_cell: String,
    /// Row groupings
    pub rows: Vec<PivotGroupConfig>,
    /// Column groupings
    pub columns: Vec<PivotGroupConfig>,
    /// Value aggregations
    pub values: Vec<PivotValueConfig>,
    /// Filters
    pub filters: Vec<PivotFilterConfig>,
    /// Value layout (horizontal or vertical)
    pub value_layout: Option<PivotValueLayout>,
}

/// Configuration for a pivot group (row or column)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotGroupConfig {
    /// Column offset in source data (0-indexed)
    pub source_column_offset: i32,
    /// Sort order
    pub sort_order: Option<SortOrder>,
    /// Whether to show totals
    pub show_totals: Option<bool>,
    /// Grouping rule (for date/time or numeric bucketing)
    pub group_rule: Option<PivotGroupRuleConfig>,
    /// Custom label for the group
    pub label: Option<String>,
}

/// Configuration for pivot group rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotGroupRuleConfig {
    /// Rule type
    pub rule_type: PivotGroupRuleType,
    /// Interval size for histogram bucketing
    pub interval_size: Option<f64>,
    /// Date-time rule configuration
    pub date_time_type: Option<DateTimeRuleType>,
}

/// Types of pivot group rules
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PivotGroupRuleType {
    Histogram,
    DateTime,
    Manual,
}

/// Date-time grouping types
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum DateTimeRuleType {
    Year,
    Month,
    Quarter,
    Week,
    Day,
    Hour,
    Minute,
    Second,
}

impl std::fmt::Display for DateTimeRuleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DateTimeRuleType::Year => write!(f, "YEAR"),
            DateTimeRuleType::Month => write!(f, "MONTH"),
            DateTimeRuleType::Quarter => write!(f, "QUARTER"),
            DateTimeRuleType::Week => write!(f, "DAY_OF_WEEK"),
            DateTimeRuleType::Day => write!(f, "DAY_OF_MONTH"),
            DateTimeRuleType::Hour => write!(f, "HOUR"),
            DateTimeRuleType::Minute => write!(f, "MINUTE"),
            DateTimeRuleType::Second => write!(f, "SECOND"),
        }
    }
}

/// Sort order for pivot groups
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SortOrder {
    Ascending,
    Descending,
}

impl std::fmt::Display for SortOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SortOrder::Ascending => write!(f, "ASCENDING"),
            SortOrder::Descending => write!(f, "DESCENDING"),
        }
    }
}

/// Configuration for pivot values (aggregations)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotValueConfig {
    /// Column offset in source data
    pub source_column_offset: Option<i32>,
    /// Custom formula (for calculated fields)
    pub formula: Option<String>,
    /// Summarization function
    pub summarize_function: SummarizeFunction,
    /// Display type (percent of total, etc.)
    pub calculated_display_type: Option<CalculatedDisplayType>,
    /// Custom name for the value
    pub name: Option<String>,
}

/// Summarization functions for pivot values
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SummarizeFunction {
    Sum,
    Count,
    CountA,
    CountUnique,
    Average,
    Max,
    Min,
    Median,
    Product,
    StdDev,
    StdDevP,
    Var,
    VarP,
    Custom,
}

impl std::fmt::Display for SummarizeFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SummarizeFunction::Sum => write!(f, "SUM"),
            SummarizeFunction::Count => write!(f, "COUNT"),
            SummarizeFunction::CountA => write!(f, "COUNTA"),
            SummarizeFunction::CountUnique => write!(f, "COUNTUNIQUE"),
            SummarizeFunction::Average => write!(f, "AVERAGE"),
            SummarizeFunction::Max => write!(f, "MAX"),
            SummarizeFunction::Min => write!(f, "MIN"),
            SummarizeFunction::Median => write!(f, "MEDIAN"),
            SummarizeFunction::Product => write!(f, "PRODUCT"),
            SummarizeFunction::StdDev => write!(f, "STDEV"),
            SummarizeFunction::StdDevP => write!(f, "STDEVP"),
            SummarizeFunction::Var => write!(f, "VAR"),
            SummarizeFunction::VarP => write!(f, "VARP"),
            SummarizeFunction::Custom => write!(f, "CUSTOM"),
        }
    }
}

impl std::str::FromStr for SummarizeFunction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_uppercase().as_str() {
            "SUM" => Ok(SummarizeFunction::Sum),
            "COUNT" => Ok(SummarizeFunction::Count),
            "COUNTA" => Ok(SummarizeFunction::CountA),
            "COUNTUNIQUE" => Ok(SummarizeFunction::CountUnique),
            "AVERAGE" | "AVG" => Ok(SummarizeFunction::Average),
            "MAX" => Ok(SummarizeFunction::Max),
            "MIN" => Ok(SummarizeFunction::Min),
            "MEDIAN" => Ok(SummarizeFunction::Median),
            "PRODUCT" => Ok(SummarizeFunction::Product),
            "STDEV" => Ok(SummarizeFunction::StdDev),
            "STDEVP" => Ok(SummarizeFunction::StdDevP),
            "VAR" => Ok(SummarizeFunction::Var),
            "VARP" => Ok(SummarizeFunction::VarP),
            "CUSTOM" => Ok(SummarizeFunction::Custom),
            _ => Err(Error::Usage(format!("Unknown summarize function: {}", s))),
        }
    }
}

/// Calculated display types for pivot values
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[allow(clippy::enum_variant_names)]
pub enum CalculatedDisplayType {
    PercentOfRowTotal,
    PercentOfColumnTotal,
    PercentOfGrandTotal,
}

impl std::fmt::Display for CalculatedDisplayType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalculatedDisplayType::PercentOfRowTotal => write!(f, "PERCENT_OF_ROW_TOTAL"),
            CalculatedDisplayType::PercentOfColumnTotal => write!(f, "PERCENT_OF_COLUMN_TOTAL"),
            CalculatedDisplayType::PercentOfGrandTotal => write!(f, "PERCENT_OF_GRAND_TOTAL"),
        }
    }
}

/// Configuration for pivot filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotFilterConfig {
    /// Column offset in source data
    pub source_column_offset: i32,
    /// List of visible values
    pub visible_values: Option<Vec<String>>,
}

/// Pivot table value layout
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PivotValueLayout {
    Horizontal,
    Vertical,
}

impl std::fmt::Display for PivotValueLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PivotValueLayout::Horizontal => write!(f, "HORIZONTAL"),
            PivotValueLayout::Vertical => write!(f, "VERTICAL"),
        }
    }
}

/// Information about an existing pivot table
#[derive(Debug, Clone)]
pub struct PivotTableInfo {
    /// Location (e.g., "Sheet1!A1")
    pub location: String,
    /// Source data range
    pub source_range: String,
    /// Row groups
    pub rows: Vec<PivotGroupInfo>,
    /// Column groups
    pub columns: Vec<PivotGroupInfo>,
    /// Values
    pub values: Vec<PivotValueInfo>,
}

/// Information about a pivot group
#[derive(Debug, Clone)]
pub struct PivotGroupInfo {
    pub source_column: i32,
    pub label: Option<String>,
    pub sort_order: Option<String>,
}

/// Information about a pivot value
#[derive(Debug, Clone)]
pub struct PivotValueInfo {
    pub source_column: Option<i32>,
    pub formula: Option<String>,
    pub summarize_function: String,
    pub name: Option<String>,
}

impl SheetsClient {
    /// List all pivot tables in a spreadsheet
    pub async fn list_pivot_tables(&self, spreadsheet_id: &str) -> Result<Vec<PivotTableInfo>> {
        let spreadsheet = self.get_spreadsheet(spreadsheet_id).await?;
        let mut pivot_tables = Vec::new();

        if let Some(sheets) = spreadsheet.sheets {
            for sheet in sheets {
                let sheet_name = sheet
                    .properties
                    .as_ref()
                    .and_then(|p| p.title.clone())
                    .unwrap_or_default();

                if let Some(data) = sheet.data {
                    for grid_data in data {
                        if let Some(row_data) = grid_data.row_data {
                            for (row_idx, row) in row_data.iter().enumerate() {
                                if let Some(values) = &row.values {
                                    for (col_idx, cell) in values.iter().enumerate() {
                                        if let Some(pivot) = &cell.pivot_table {
                                            pivot_tables.push(extract_pivot_info(
                                                pivot,
                                                &sheet_name,
                                                row_idx,
                                                col_idx,
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(pivot_tables)
    }

    /// Create a pivot table
    pub async fn create_pivot_table(
        &self,
        spreadsheet_id: &str,
        config: PivotTableConfig,
    ) -> Result<String> {
        // Parse the anchor cell location
        let anchor = Range::parse(&config.anchor_cell)
            .ok_or_else(|| Error::InvalidRange(config.anchor_cell.clone()))?;

        // Get sheet ID for the anchor
        let sheet_name = anchor.sheet.as_deref().unwrap_or("Sheet1");
        let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
        let sheet_id = sheet.id;

        // Parse source range
        let source = Range::parse(&config.source_range)
            .ok_or_else(|| Error::InvalidRange(config.source_range.clone()))?;

        let source_sheet_name = source.sheet.as_deref().unwrap_or("Sheet1");
        let source_sheet = self
            .get_sheet_by_name(spreadsheet_id, source_sheet_name)
            .await?;

        // Build the pivot table
        let pivot_table = build_pivot_table(&config, source_sheet.id, &source)?;

        // Create the cell data with pivot table
        let cell_data = CellData {
            pivot_table: Some(pivot_table),
            ..Default::default()
        };

        // Create update cells request
        let request = Request {
            update_cells: Some(UpdateCellsRequest {
                rows: Some(vec![google_sheets4::api::RowData {
                    values: Some(vec![cell_data]),
                }]),
                start: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(anchor.start.row_index() as i32),
                    column_index: Some(anchor.start.column_index() as i32),
                }),
                fields: Some(google_sheets4::FieldMask::new(&["pivotTable"])),
                ..Default::default()
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;

        Ok(config.anchor_cell)
    }

    /// Delete a pivot table by clearing the anchor cell
    pub async fn delete_pivot_table(&self, spreadsheet_id: &str, location: &str) -> Result<()> {
        self.clear_values(spreadsheet_id, location).await?;
        Ok(())
    }
}

/// Build a PivotTable from configuration
fn build_pivot_table(
    config: &PivotTableConfig,
    source_sheet_id: i32,
    source_range: &Range,
) -> Result<PivotTable> {
    // Build source grid range
    let source_grid = GridRange {
        sheet_id: Some(source_sheet_id),
        start_row_index: Some(source_range.start.row_index() as i32),
        end_row_index: source_range.end.as_ref().map(|e| e.row_index() as i32 + 1),
        start_column_index: Some(source_range.start.column_index() as i32),
        end_column_index: source_range
            .end
            .as_ref()
            .map(|e| e.column_index() as i32 + 1),
    };

    // Build row groups
    let rows: Vec<PivotGroup> = config.rows.iter().map(build_pivot_group).collect();

    // Build column groups
    let columns: Vec<PivotGroup> = config.columns.iter().map(build_pivot_group).collect();

    // Build values
    let values: Vec<PivotValue> = config.values.iter().map(build_pivot_value).collect();

    Ok(PivotTable {
        source: Some(source_grid),
        rows: if rows.is_empty() { None } else { Some(rows) },
        columns: if columns.is_empty() {
            None
        } else {
            Some(columns)
        },
        values: if values.is_empty() {
            None
        } else {
            Some(values)
        },
        value_layout: config.value_layout.as_ref().map(|l| l.to_string()),
        ..Default::default()
    })
}

/// Build a PivotGroup from configuration
fn build_pivot_group(config: &PivotGroupConfig) -> PivotGroup {
    PivotGroup {
        source_column_offset: Some(config.source_column_offset),
        sort_order: config.sort_order.as_ref().map(|s| s.to_string()),
        show_totals: config.show_totals,
        label: config.label.clone(),
        ..Default::default()
    }
}

/// Build a PivotValue from configuration
fn build_pivot_value(config: &PivotValueConfig) -> PivotValue {
    PivotValue {
        source_column_offset: config.source_column_offset,
        formula: config.formula.clone(),
        summarize_function: Some(config.summarize_function.to_string()),
        calculated_display_type: config
            .calculated_display_type
            .as_ref()
            .map(|t| t.to_string()),
        name: config.name.clone(),
        ..Default::default()
    }
}

/// Extract pivot table info from API response
fn extract_pivot_info(
    pivot: &PivotTable,
    sheet_name: &str,
    row: usize,
    col: usize,
) -> PivotTableInfo {
    let location = format!(
        "{}!{}{}",
        sheet_name,
        super::types::CellRef::index_to_column(col as u32),
        row + 1
    );

    let source_range = pivot
        .source
        .as_ref()
        .map(format_grid_range)
        .unwrap_or_default();

    let rows = pivot
        .rows
        .as_ref()
        .map(|groups| {
            groups
                .iter()
                .map(|g| PivotGroupInfo {
                    source_column: g.source_column_offset.unwrap_or(0),
                    label: g.label.clone(),
                    sort_order: g.sort_order.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    let columns = pivot
        .columns
        .as_ref()
        .map(|groups| {
            groups
                .iter()
                .map(|g| PivotGroupInfo {
                    source_column: g.source_column_offset.unwrap_or(0),
                    label: g.label.clone(),
                    sort_order: g.sort_order.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    let values = pivot
        .values
        .as_ref()
        .map(|vals| {
            vals.iter()
                .map(|v| PivotValueInfo {
                    source_column: v.source_column_offset,
                    formula: v.formula.clone(),
                    summarize_function: v.summarize_function.clone().unwrap_or_default(),
                    name: v.name.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    PivotTableInfo {
        location,
        source_range,
        rows,
        columns,
        values,
    }
}

/// Format a GridRange as a string
fn format_grid_range(range: &GridRange) -> String {
    // This is a simplified implementation
    format!(
        "Sheet{}!R{}C{}:R{}C{}",
        range.sheet_id.unwrap_or(0),
        range.start_row_index.unwrap_or(0) + 1,
        range.start_column_index.unwrap_or(0) + 1,
        range.end_row_index.unwrap_or(0),
        range.end_column_index.unwrap_or(0),
    )
}
