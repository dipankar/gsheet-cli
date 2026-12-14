//! Cell formatting operations
//!
//! Provides comprehensive cell and range formatting including:
//! - Text formatting (bold, italic, underline, strikethrough)
//! - Colors (background, foreground)
//! - Borders (all sides with style and color)
//! - Alignment and wrapping
//! - Number formats
//! - Cell merging

use crate::error::Result;
use google_sheets4::api::{
    Border, CellData, CellFormat, DimensionProperties, DimensionRange, GridRange,
    MergeCellsRequest, NumberFormat, RepeatCellRequest, Request, TextFormat, UnmergeCellsRequest,
    UpdateBordersRequest, UpdateDimensionPropertiesRequest,
};
use google_sheets4::FieldMask;

use super::client::SheetsClient;
use super::types::{Color, Range};

impl SheetsClient {
    /// Apply cell formatting to a range
    pub async fn format_cells(
        &self,
        spreadsheet_id: &str,
        range: &str,
        format: CellFormatOptions,
    ) -> Result<()> {
        let parsed_range = Range::parse(range)
            .ok_or_else(|| crate::error::Error::InvalidRange(range.to_string()))?;

        // Get sheet ID if sheet name is specified
        let sheet_id = if let Some(sheet_name) = &parsed_range.sheet {
            let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
            sheet.id
        } else {
            // Use first sheet
            let sheets = self.list_sheets(spreadsheet_id).await?;
            sheets.first().map(|s| s.id).unwrap_or(0)
        };

        let grid_range = create_grid_range(sheet_id, &parsed_range);
        let cell_format = format.to_api_format();

        let request = Request {
            repeat_cell: Some(RepeatCellRequest {
                range: Some(grid_range),
                cell: Some(CellData {
                    user_entered_format: Some(cell_format.clone()),
                    ..Default::default()
                }),
                fields: Some(format.fields_mask()),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Set background color
    #[allow(dead_code)]
    pub async fn set_background_color(
        &self,
        spreadsheet_id: &str,
        range: &str,
        color: Color,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                background_color: Some(color),
                ..Default::default()
            },
        )
        .await
    }

    /// Set text color
    #[allow(dead_code)]
    pub async fn set_text_color(
        &self,
        spreadsheet_id: &str,
        range: &str,
        color: Color,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                foreground_color: Some(color),
                ..Default::default()
            },
        )
        .await
    }

    /// Set bold
    pub async fn set_bold(&self, spreadsheet_id: &str, range: &str, bold: bool) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                bold: Some(bold),
                ..Default::default()
            },
        )
        .await
    }

    /// Set italic
    pub async fn set_italic(&self, spreadsheet_id: &str, range: &str, italic: bool) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                italic: Some(italic),
                ..Default::default()
            },
        )
        .await
    }

    /// Set font size
    #[allow(dead_code)]
    pub async fn set_font_size(&self, spreadsheet_id: &str, range: &str, size: i32) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                font_size: Some(size),
                ..Default::default()
            },
        )
        .await
    }

    /// Set number format
    pub async fn set_number_format(
        &self,
        spreadsheet_id: &str,
        range: &str,
        pattern: &str,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                number_format_pattern: Some(pattern.to_string()),
                ..Default::default()
            },
        )
        .await
    }

    /// Set horizontal alignment
    #[allow(dead_code)]
    pub async fn set_horizontal_alignment(
        &self,
        spreadsheet_id: &str,
        range: &str,
        alignment: HorizontalAlignment,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                horizontal_alignment: Some(alignment),
                ..Default::default()
            },
        )
        .await
    }

    /// Set vertical alignment
    #[allow(dead_code)]
    pub async fn set_vertical_alignment(
        &self,
        spreadsheet_id: &str,
        range: &str,
        alignment: VerticalAlignment,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                vertical_alignment: Some(alignment),
                ..Default::default()
            },
        )
        .await
    }

    /// Set underline
    pub async fn set_underline(
        &self,
        spreadsheet_id: &str,
        range: &str,
        underline: bool,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                underline: Some(underline),
                ..Default::default()
            },
        )
        .await
    }

    /// Set strikethrough
    pub async fn set_strikethrough(
        &self,
        spreadsheet_id: &str,
        range: &str,
        strikethrough: bool,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                strikethrough: Some(strikethrough),
                ..Default::default()
            },
        )
        .await
    }

    /// Set text wrap
    pub async fn set_wrap(
        &self,
        spreadsheet_id: &str,
        range: &str,
        wrap: WrapStrategy,
    ) -> Result<()> {
        self.format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                wrap_strategy: Some(wrap),
                ..Default::default()
            },
        )
        .await
    }

    /// Set borders on a range
    pub async fn set_borders(
        &self,
        spreadsheet_id: &str,
        range: &str,
        border_config: BorderConfig,
    ) -> Result<()> {
        let parsed_range = Range::parse(range)
            .ok_or_else(|| crate::error::Error::InvalidRange(range.to_string()))?;

        let sheet_id = if let Some(sheet_name) = &parsed_range.sheet {
            let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
            sheet.id
        } else {
            let sheets = self.list_sheets(spreadsheet_id).await?;
            sheets.first().map(|s| s.id).unwrap_or(0)
        };

        let grid_range = create_grid_range(sheet_id, &parsed_range);

        let request = Request {
            update_borders: Some(UpdateBordersRequest {
                range: Some(grid_range),
                top: border_config.top.as_ref().map(|s| s.to_api_border()),
                bottom: border_config.bottom.as_ref().map(|s| s.to_api_border()),
                left: border_config.left.as_ref().map(|s| s.to_api_border()),
                right: border_config.right.as_ref().map(|s| s.to_api_border()),
                inner_horizontal: border_config
                    .inner_horizontal
                    .as_ref()
                    .map(|s| s.to_api_border()),
                inner_vertical: border_config
                    .inner_vertical
                    .as_ref()
                    .map(|s| s.to_api_border()),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Merge cells in a range
    pub async fn merge_cells(
        &self,
        spreadsheet_id: &str,
        range: &str,
        merge_type: MergeType,
    ) -> Result<()> {
        let parsed_range = Range::parse(range)
            .ok_or_else(|| crate::error::Error::InvalidRange(range.to_string()))?;

        let sheet_id = if let Some(sheet_name) = &parsed_range.sheet {
            let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
            sheet.id
        } else {
            let sheets = self.list_sheets(spreadsheet_id).await?;
            sheets.first().map(|s| s.id).unwrap_or(0)
        };

        let grid_range = create_grid_range(sheet_id, &parsed_range);

        let request = Request {
            merge_cells: Some(MergeCellsRequest {
                range: Some(grid_range),
                merge_type: Some(merge_type.to_string()),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Unmerge cells in a range
    pub async fn unmerge_cells(&self, spreadsheet_id: &str, range: &str) -> Result<()> {
        let parsed_range = Range::parse(range)
            .ok_or_else(|| crate::error::Error::InvalidRange(range.to_string()))?;

        let sheet_id = if let Some(sheet_name) = &parsed_range.sheet {
            let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
            sheet.id
        } else {
            let sheets = self.list_sheets(spreadsheet_id).await?;
            sheets.first().map(|s| s.id).unwrap_or(0)
        };

        let grid_range = create_grid_range(sheet_id, &parsed_range);

        let request = Request {
            unmerge_cells: Some(UnmergeCellsRequest {
                range: Some(grid_range),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Set column width
    pub async fn set_column_width(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_col: i32,
        end_col: i32,
        width: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("COLUMNS".to_string()),
                    start_index: Some(start_col),
                    end_index: Some(end_col),
                }),
                properties: Some(DimensionProperties {
                    pixel_size: Some(width),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["pixelSize"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Set row height
    pub async fn set_row_height(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_row: i32,
        end_row: i32,
        height: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("ROWS".to_string()),
                    start_index: Some(start_row),
                    end_index: Some(end_row),
                }),
                properties: Some(DimensionProperties {
                    pixel_size: Some(height),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["pixelSize"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Hide rows
    pub async fn hide_rows(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_row: i32,
        end_row: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("ROWS".to_string()),
                    start_index: Some(start_row),
                    end_index: Some(end_row),
                }),
                properties: Some(DimensionProperties {
                    hidden_by_user: Some(true),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["hiddenByUser"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Show (unhide) rows
    pub async fn show_rows(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_row: i32,
        end_row: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("ROWS".to_string()),
                    start_index: Some(start_row),
                    end_index: Some(end_row),
                }),
                properties: Some(DimensionProperties {
                    hidden_by_user: Some(false),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["hiddenByUser"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Hide columns
    pub async fn hide_columns(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_col: i32,
        end_col: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("COLUMNS".to_string()),
                    start_index: Some(start_col),
                    end_index: Some(end_col),
                }),
                properties: Some(DimensionProperties {
                    hidden_by_user: Some(true),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["hiddenByUser"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Show (unhide) columns
    pub async fn show_columns(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_col: i32,
        end_col: i32,
    ) -> Result<()> {
        let request = Request {
            update_dimension_properties: Some(UpdateDimensionPropertiesRequest {
                range: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("COLUMNS".to_string()),
                    start_index: Some(start_col),
                    end_index: Some(end_col),
                }),
                properties: Some(DimensionProperties {
                    hidden_by_user: Some(false),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["hiddenByUser"])),
                data_source_sheet_range: None,
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Auto-resize columns to fit content
    pub async fn auto_resize_columns(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_col: i32,
        end_col: i32,
    ) -> Result<()> {
        let request = Request {
            auto_resize_dimensions: Some(google_sheets4::api::AutoResizeDimensionsRequest {
                dimensions: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("COLUMNS".to_string()),
                    start_index: Some(start_col),
                    end_index: Some(end_col),
                }),
                ..Default::default()
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Auto-resize rows to fit content
    pub async fn auto_resize_rows(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        start_row: i32,
        end_row: i32,
    ) -> Result<()> {
        let request = Request {
            auto_resize_dimensions: Some(google_sheets4::api::AutoResizeDimensionsRequest {
                dimensions: Some(DimensionRange {
                    sheet_id: Some(sheet_id),
                    dimension: Some("ROWS".to_string()),
                    start_index: Some(start_row),
                    end_index: Some(end_row),
                }),
                ..Default::default()
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }
}

/// Options for cell formatting
#[derive(Debug, Clone, Default)]
pub struct CellFormatOptions {
    pub background_color: Option<Color>,
    pub foreground_color: Option<Color>,
    pub font_family: Option<String>,
    pub font_size: Option<i32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub strikethrough: Option<bool>,
    pub underline: Option<bool>,
    pub horizontal_alignment: Option<HorizontalAlignment>,
    pub vertical_alignment: Option<VerticalAlignment>,
    pub wrap_strategy: Option<WrapStrategy>,
    pub number_format_pattern: Option<String>,
}

impl CellFormatOptions {
    /// Convert to API CellFormat
    pub fn to_api_format(&self) -> CellFormat {
        let mut format = CellFormat::default();

        if let Some(color) = &self.background_color {
            format.background_color = Some(color.to_api_color());
        }

        let mut text_format = TextFormat::default();
        let mut has_text_format = false;

        if let Some(color) = &self.foreground_color {
            text_format.foreground_color = Some(color.to_api_color());
            has_text_format = true;
        }
        if let Some(family) = &self.font_family {
            text_format.font_family = Some(family.clone());
            has_text_format = true;
        }
        if let Some(size) = self.font_size {
            text_format.font_size = Some(size);
            has_text_format = true;
        }
        if let Some(bold) = self.bold {
            text_format.bold = Some(bold);
            has_text_format = true;
        }
        if let Some(italic) = self.italic {
            text_format.italic = Some(italic);
            has_text_format = true;
        }
        if let Some(strikethrough) = self.strikethrough {
            text_format.strikethrough = Some(strikethrough);
            has_text_format = true;
        }
        if let Some(underline) = self.underline {
            text_format.underline = Some(underline);
            has_text_format = true;
        }

        if has_text_format {
            format.text_format = Some(text_format);
        }

        if let Some(alignment) = &self.horizontal_alignment {
            format.horizontal_alignment = Some(alignment.to_string());
        }
        if let Some(alignment) = &self.vertical_alignment {
            format.vertical_alignment = Some(alignment.to_string());
        }
        if let Some(wrap) = &self.wrap_strategy {
            format.wrap_strategy = Some(wrap.to_string());
        }

        if let Some(pattern) = &self.number_format_pattern {
            format.number_format = Some(NumberFormat {
                type_: Some("NUMBER".to_string()),
                pattern: Some(pattern.clone()),
            });
        }

        format
    }

    /// Generate fields mask for the update
    pub fn fields_mask(&self) -> FieldMask {
        let mut fields = Vec::new();

        if self.background_color.is_some() {
            fields.push("userEnteredFormat.backgroundColor");
        }
        if self.foreground_color.is_some() {
            fields.push("userEnteredFormat.textFormat.foregroundColor");
        }
        if self.font_family.is_some() {
            fields.push("userEnteredFormat.textFormat.fontFamily");
        }
        if self.font_size.is_some() {
            fields.push("userEnteredFormat.textFormat.fontSize");
        }
        if self.bold.is_some() {
            fields.push("userEnteredFormat.textFormat.bold");
        }
        if self.italic.is_some() {
            fields.push("userEnteredFormat.textFormat.italic");
        }
        if self.strikethrough.is_some() {
            fields.push("userEnteredFormat.textFormat.strikethrough");
        }
        if self.underline.is_some() {
            fields.push("userEnteredFormat.textFormat.underline");
        }
        if self.horizontal_alignment.is_some() {
            fields.push("userEnteredFormat.horizontalAlignment");
        }
        if self.vertical_alignment.is_some() {
            fields.push("userEnteredFormat.verticalAlignment");
        }
        if self.wrap_strategy.is_some() {
            fields.push("userEnteredFormat.wrapStrategy");
        }
        if self.number_format_pattern.is_some() {
            fields.push("userEnteredFormat.numberFormat");
        }

        FieldMask::new(&fields)
    }
}

/// Horizontal alignment options
#[derive(Debug, Clone, Copy)]
pub enum HorizontalAlignment {
    Left,
    Center,
    Right,
}

impl std::fmt::Display for HorizontalAlignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HorizontalAlignment::Left => write!(f, "LEFT"),
            HorizontalAlignment::Center => write!(f, "CENTER"),
            HorizontalAlignment::Right => write!(f, "RIGHT"),
        }
    }
}

/// Vertical alignment options
#[derive(Debug, Clone, Copy)]
pub enum VerticalAlignment {
    Top,
    Middle,
    Bottom,
}

impl std::fmt::Display for VerticalAlignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerticalAlignment::Top => write!(f, "TOP"),
            VerticalAlignment::Middle => write!(f, "MIDDLE"),
            VerticalAlignment::Bottom => write!(f, "BOTTOM"),
        }
    }
}

/// Text wrap strategy
#[derive(Debug, Clone, Copy)]
pub enum WrapStrategy {
    OverflowCell,
    Clip,
    Wrap,
}

impl std::fmt::Display for WrapStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WrapStrategy::OverflowCell => write!(f, "OVERFLOW_CELL"),
            WrapStrategy::Clip => write!(f, "CLIP"),
            WrapStrategy::Wrap => write!(f, "WRAP"),
        }
    }
}

/// Create a GridRange from a parsed Range
fn create_grid_range(sheet_id: i32, range: &Range) -> GridRange {
    let start_row = range.start.row_index() as i32;
    let start_col = range.start.column_index() as i32;

    let (end_row, end_col) = match &range.end {
        Some(end) => (end.row_index() as i32 + 1, end.column_index() as i32 + 1),
        None => (start_row + 1, start_col + 1),
    };

    GridRange {
        sheet_id: Some(sheet_id),
        start_row_index: Some(start_row),
        end_row_index: Some(end_row),
        start_column_index: Some(start_col),
        end_column_index: Some(end_col),
    }
}

/// Border configuration for cells
#[derive(Debug, Clone, Default)]
pub struct BorderConfig {
    pub top: Option<BorderStyle>,
    pub bottom: Option<BorderStyle>,
    pub left: Option<BorderStyle>,
    pub right: Option<BorderStyle>,
    pub inner_horizontal: Option<BorderStyle>,
    pub inner_vertical: Option<BorderStyle>,
}

impl BorderConfig {
    /// Create a border config with all borders set to the same style
    pub fn all(style: BorderStyle) -> Self {
        Self {
            top: Some(style.clone()),
            bottom: Some(style.clone()),
            left: Some(style.clone()),
            right: Some(style.clone()),
            inner_horizontal: Some(style.clone()),
            inner_vertical: Some(style),
        }
    }

    /// Create an outer border only
    pub fn outer(style: BorderStyle) -> Self {
        Self {
            top: Some(style.clone()),
            bottom: Some(style.clone()),
            left: Some(style.clone()),
            right: Some(style),
            inner_horizontal: None,
            inner_vertical: None,
        }
    }
}

/// Border style configuration
#[derive(Debug, Clone)]
pub struct BorderStyle {
    pub style: BorderStyleType,
    pub color: Option<Color>,
    pub width: Option<i32>,
}

#[allow(dead_code)]
impl BorderStyle {
    pub fn solid(color: Option<Color>) -> Self {
        Self {
            style: BorderStyleType::Solid,
            color,
            width: None,
        }
    }

    pub fn dashed(color: Option<Color>) -> Self {
        Self {
            style: BorderStyleType::Dashed,
            color,
            width: None,
        }
    }

    pub fn dotted(color: Option<Color>) -> Self {
        Self {
            style: BorderStyleType::Dotted,
            color,
            width: None,
        }
    }

    pub fn double(color: Option<Color>) -> Self {
        Self {
            style: BorderStyleType::Double,
            color,
            width: None,
        }
    }

    fn to_api_border(&self) -> Border {
        Border {
            style: Some(self.style.to_string()),
            color: self.color.as_ref().map(|c| c.to_api_color()),
            width: self.width,
            color_style: None,
        }
    }
}

/// Border style types
#[derive(Debug, Clone, Copy)]
pub enum BorderStyleType {
    None,
    Solid,
    SolidMedium,
    SolidThick,
    Dashed,
    Dotted,
    Double,
}

impl std::fmt::Display for BorderStyleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BorderStyleType::None => write!(f, "NONE"),
            BorderStyleType::Solid => write!(f, "SOLID"),
            BorderStyleType::SolidMedium => write!(f, "SOLID_MEDIUM"),
            BorderStyleType::SolidThick => write!(f, "SOLID_THICK"),
            BorderStyleType::Dashed => write!(f, "DASHED"),
            BorderStyleType::Dotted => write!(f, "DOTTED"),
            BorderStyleType::Double => write!(f, "DOUBLE"),
        }
    }
}

impl std::str::FromStr for BorderStyleType {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_uppercase().as_str() {
            "NONE" => Ok(BorderStyleType::None),
            "SOLID" => Ok(BorderStyleType::Solid),
            "SOLID_MEDIUM" | "MEDIUM" => Ok(BorderStyleType::SolidMedium),
            "SOLID_THICK" | "THICK" => Ok(BorderStyleType::SolidThick),
            "DASHED" => Ok(BorderStyleType::Dashed),
            "DOTTED" => Ok(BorderStyleType::Dotted),
            "DOUBLE" => Ok(BorderStyleType::Double),
            _ => Err(crate::error::Error::Usage(format!(
                "Unknown border style: {}",
                s
            ))),
        }
    }
}

/// Merge type for cell merging
#[derive(Debug, Clone, Copy)]
pub enum MergeType {
    /// Merge all cells into one
    All,
    /// Merge cells in each column
    Columns,
    /// Merge cells in each row
    Rows,
}

impl std::fmt::Display for MergeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MergeType::All => write!(f, "MERGE_ALL"),
            MergeType::Columns => write!(f, "MERGE_COLUMNS"),
            MergeType::Rows => write!(f, "MERGE_ROWS"),
        }
    }
}

impl std::str::FromStr for MergeType {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_uppercase().as_str() {
            "ALL" | "MERGE_ALL" => Ok(MergeType::All),
            "COLUMNS" | "MERGE_COLUMNS" => Ok(MergeType::Columns),
            "ROWS" | "MERGE_ROWS" => Ok(MergeType::Rows),
            _ => Err(crate::error::Error::Usage(format!(
                "Unknown merge type: {}",
                s
            ))),
        }
    }
}
