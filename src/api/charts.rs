//! Chart operations
//!
//! Supports creating and managing various chart types including:
//! - Basic charts: Line, Bar, Column, Area, Scatter, Pie, Combo
//! - Advanced charts: Bubble, Candlestick, Histogram, TreeMap, Scorecard, Waterfall, Org

use crate::error::{Error, Result};
use google_sheets4::api::{
    AddChartRequest, BasicChartDomain, BasicChartSeries, BasicChartSpec, BubbleChartSpec,
    CandlestickChartSpec, CandlestickData, CandlestickDomain, CandlestickSeries, ChartData,
    ChartSourceRange, ChartSpec, DeleteEmbeddedObjectRequest, EmbeddedChart,
    EmbeddedObjectPosition, GridRange, HistogramChartSpec, OrgChartSpec, OverlayPosition, Request,
    ScorecardChartSpec, TreemapChartSpec, UpdateChartSpecRequest,
    UpdateEmbeddedObjectPositionRequest, WaterfallChartSpec,
};
use serde::{Deserialize, Serialize};

use super::client::SheetsClient;
use super::types::Range;

impl SheetsClient {
    /// List all charts in a spreadsheet
    pub async fn list_charts(&self, spreadsheet_id: &str) -> Result<Vec<ChartInfo>> {
        let spreadsheet = self.get_spreadsheet(spreadsheet_id).await?;

        let mut charts = Vec::new();

        if let Some(sheets) = spreadsheet.sheets {
            for sheet in sheets {
                let sheet_id = sheet
                    .properties
                    .as_ref()
                    .and_then(|p| p.sheet_id)
                    .unwrap_or(0);
                let sheet_name = sheet
                    .properties
                    .as_ref()
                    .and_then(|p| p.title.clone())
                    .unwrap_or_default();

                if let Some(embedded_charts) = sheet.charts {
                    for chart in embedded_charts {
                        charts.push(ChartInfo::from_embedded_chart(
                            &chart,
                            sheet_id,
                            &sheet_name,
                        ));
                    }
                }
            }
        }

        Ok(charts)
    }

    /// Create a new chart
    #[allow(dead_code)]
    pub async fn create_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        chart_type: ChartType,
        data_range: &str,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let parsed_range =
            Range::parse(data_range).ok_or_else(|| Error::InvalidRange(data_range.to_string()))?;

        let grid_range = GridRange {
            sheet_id: Some(sheet_id),
            start_row_index: Some(parsed_range.start.row_index() as i32),
            end_row_index: parsed_range.end.as_ref().map(|e| e.row_index() as i32 + 1),
            start_column_index: Some(parsed_range.start.column_index() as i32),
            end_column_index: parsed_range
                .end
                .as_ref()
                .map(|e| e.column_index() as i32 + 1),
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            basic_chart: Some(BasicChartSpec {
                chart_type: Some(chart_type.to_string()),
                domains: Some(vec![BasicChartDomain {
                    domain: Some(ChartData {
                        source_range: Some(ChartSourceRange {
                            sources: Some(vec![grid_range.clone()]),
                        }),
                        ..Default::default()
                    }),
                    reversed: None,
                }]),
                series: Some(vec![]),
                ..Default::default()
            }),
            ..Default::default()
        };

        let pos = position.unwrap_or_default();
        let embedded_position = EmbeddedObjectPosition {
            overlay_position: Some(OverlayPosition {
                anchor_cell: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(pos.row),
                    column_index: Some(pos.col),
                }),
                offset_x_pixels: Some(pos.offset_x),
                offset_y_pixels: Some(pos.offset_y),
                width_pixels: Some(pos.width),
                height_pixels: Some(pos.height),
            }),
            ..Default::default()
        };

        let request = Request {
            add_chart: Some(AddChartRequest {
                chart: Some(EmbeddedChart {
                    spec: Some(chart_spec),
                    position: Some(embedded_position),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        let chart_id = response
            .replies
            .into_iter()
            .find_map(|r| r.add_chart)
            .and_then(|r| r.chart)
            .and_then(|c| c.chart_id)
            .ok_or_else(|| Error::Other("Failed to get new chart ID".into()))?;

        Ok(chart_id)
    }

    /// Delete a chart
    pub async fn delete_chart(&self, spreadsheet_id: &str, chart_id: i32) -> Result<()> {
        let request = Request {
            delete_embedded_object: Some(DeleteEmbeddedObjectRequest {
                object_id: Some(chart_id),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Update chart specification
    pub async fn update_chart(
        &self,
        spreadsheet_id: &str,
        chart_id: i32,
        chart_spec: ChartSpec,
    ) -> Result<()> {
        let request = Request {
            update_chart_spec: Some(UpdateChartSpecRequest {
                chart_id: Some(chart_id),
                spec: Some(chart_spec),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Get a specific chart by ID
    pub async fn get_chart(&self, spreadsheet_id: &str, chart_id: i32) -> Result<ChartInfo> {
        let charts = self.list_charts(spreadsheet_id).await?;
        charts
            .into_iter()
            .find(|c| c.chart_id == chart_id)
            .ok_or(Error::ChartNotFound(chart_id))
    }

    /// Move and resize a chart
    pub async fn move_chart(
        &self,
        spreadsheet_id: &str,
        chart_id: i32,
        sheet_id: i32,
        position: ChartPosition,
    ) -> Result<()> {
        let new_position = EmbeddedObjectPosition {
            overlay_position: Some(OverlayPosition {
                anchor_cell: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(position.row),
                    column_index: Some(position.col),
                }),
                offset_x_pixels: Some(position.offset_x),
                offset_y_pixels: Some(position.offset_y),
                width_pixels: Some(position.width),
                height_pixels: Some(position.height),
            }),
            ..Default::default()
        };

        let request = Request {
            update_embedded_object_position: Some(UpdateEmbeddedObjectPositionRequest {
                object_id: Some(chart_id),
                new_position: Some(new_position),
                fields: Some(google_sheets4::FieldMask::new(&["overlayPosition"])),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Create a chart with full options
    pub async fn create_chart_advanced(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        config: ChartConfig,
    ) -> Result<i32> {
        let chart_spec = config.to_chart_spec(sheet_id)?;

        let position = config.position.clone().unwrap_or_default();
        let embedded_position = EmbeddedObjectPosition {
            overlay_position: Some(OverlayPosition {
                anchor_cell: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(position.row),
                    column_index: Some(position.col),
                }),
                offset_x_pixels: Some(position.offset_x),
                offset_y_pixels: Some(position.offset_y),
                width_pixels: Some(position.width),
                height_pixels: Some(position.height),
            }),
            ..Default::default()
        };

        let request = Request {
            add_chart: Some(AddChartRequest {
                chart: Some(EmbeddedChart {
                    spec: Some(chart_spec),
                    position: Some(embedded_position),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        let chart_id = response
            .replies
            .into_iter()
            .find_map(|r| r.add_chart)
            .and_then(|r| r.chart)
            .and_then(|c| c.chart_id)
            .ok_or_else(|| Error::Other("Failed to get new chart ID".into()))?;

        Ok(chart_id)
    }

    /// Create a bubble chart
    #[allow(clippy::too_many_arguments)]
    pub async fn create_bubble_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        x_data_range: &str,
        y_data_range: &str,
        series_range: Option<&str>,
        bubble_sizes_range: Option<&str>,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let x_range = self.parse_to_grid_range(x_data_range, sheet_id)?;
        let y_range = self.parse_to_grid_range(y_data_range, sheet_id)?;

        let bubble_spec = BubbleChartSpec {
            bubble_labels: series_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            domain: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![x_range]),
                }),
                ..Default::default()
            }),
            series: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![y_range]),
                }),
                ..Default::default()
            }),
            bubble_sizes: bubble_sizes_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            bubble_chart: Some(bubble_spec),
            ..Default::default()
        };

        let pos = position.unwrap_or_default();
        let embedded_position = EmbeddedObjectPosition {
            overlay_position: Some(OverlayPosition {
                anchor_cell: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(pos.row),
                    column_index: Some(pos.col),
                }),
                offset_x_pixels: Some(pos.offset_x),
                offset_y_pixels: Some(pos.offset_y),
                width_pixels: Some(pos.width),
                height_pixels: Some(pos.height),
            }),
            ..Default::default()
        };

        let request = Request {
            add_chart: Some(AddChartRequest {
                chart: Some(EmbeddedChart {
                    spec: Some(chart_spec),
                    position: Some(embedded_position),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        response
            .replies
            .into_iter()
            .find_map(|r| r.add_chart)
            .and_then(|r| r.chart)
            .and_then(|c| c.chart_id)
            .ok_or_else(|| Error::Other("Failed to get chart ID".into()))
    }

    /// Create a candlestick chart
    pub async fn create_candlestick_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        data_range: &str,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let range = self.parse_to_grid_range(data_range, sheet_id)?;

        // Helper to create a CandlestickSeries with chart data
        let make_series = |r: GridRange| CandlestickSeries {
            data: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![r]),
                }),
                ..Default::default()
            }),
        };

        let candlestick_spec = CandlestickChartSpec {
            domain: Some(CandlestickDomain {
                data: Some(ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![range.clone()]),
                    }),
                    ..Default::default()
                }),
                reversed: None,
            }),
            data: Some(vec![CandlestickData {
                low_series: Some(make_series(range.clone())),
                open_series: Some(make_series(range.clone())),
                close_series: Some(make_series(range.clone())),
                high_series: Some(make_series(range)),
            }]),
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            candlestick_chart: Some(candlestick_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Create a histogram chart
    pub async fn create_histogram_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        data_range: &str,
        bucket_size: Option<f64>,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let range = self.parse_to_grid_range(data_range, sheet_id)?;

        let histogram_spec = HistogramChartSpec {
            series: Some(vec![google_sheets4::api::HistogramSeries {
                data: Some(ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![range]),
                    }),
                    ..Default::default()
                }),
                bar_color: None,
                bar_color_style: None,
            }]),
            bucket_size,
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            histogram_chart: Some(histogram_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Create a scorecard chart
    pub async fn create_scorecard_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        key_value_range: &str,
        baseline_range: Option<&str>,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let key_range = self.parse_to_grid_range(key_value_range, sheet_id)?;

        let scorecard_spec = ScorecardChartSpec {
            key_value_data: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![key_range]),
                }),
                ..Default::default()
            }),
            baseline_value_data: baseline_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            scorecard_chart: Some(scorecard_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Create a treemap chart
    #[allow(clippy::too_many_arguments)]
    pub async fn create_treemap_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        labels_range: &str,
        parent_labels_range: Option<&str>,
        sizes_range: &str,
        colors_range: Option<&str>,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let labels = self.parse_to_grid_range(labels_range, sheet_id)?;
        let sizes = self.parse_to_grid_range(sizes_range, sheet_id)?;

        let treemap_spec = TreemapChartSpec {
            labels: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![labels]),
                }),
                ..Default::default()
            }),
            parent_labels: parent_labels_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            size_data: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![sizes]),
                }),
                ..Default::default()
            }),
            color_data: colors_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            treemap_chart: Some(treemap_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Create a waterfall chart
    pub async fn create_waterfall_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        data_range: &str,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let range = self.parse_to_grid_range(data_range, sheet_id)?;

        let waterfall_spec = WaterfallChartSpec {
            domain: Some(google_sheets4::api::WaterfallChartDomain {
                data: Some(ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![range.clone()]),
                    }),
                    ..Default::default()
                }),
                reversed: None,
            }),
            series: Some(vec![google_sheets4::api::WaterfallChartSeries {
                data: Some(ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![range]),
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            waterfall_chart: Some(waterfall_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Create an org chart
    #[allow(clippy::too_many_arguments)]
    pub async fn create_org_chart(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        labels_range: &str,
        parent_labels_range: Option<&str>,
        tooltips_range: Option<&str>,
        title: Option<&str>,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let labels = self.parse_to_grid_range(labels_range, sheet_id)?;

        let org_spec = OrgChartSpec {
            labels: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![labels]),
                }),
                ..Default::default()
            }),
            parent_labels: parent_labels_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            tooltips: tooltips_range
                .map(|r| self.parse_to_grid_range(r, sheet_id))
                .transpose()?
                .map(|r| ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![r]),
                    }),
                    ..Default::default()
                }),
            ..Default::default()
        };

        let chart_spec = ChartSpec {
            title: title.map(|t| t.to_string()),
            org_chart: Some(org_spec),
            ..Default::default()
        };

        self.create_chart_from_spec(spreadsheet_id, sheet_id, chart_spec, position)
            .await
    }

    /// Update chart title
    pub async fn update_chart_title(
        &self,
        spreadsheet_id: &str,
        chart_id: i32,
        title: &str,
    ) -> Result<()> {
        // Get the current chart spec
        let _chart = self.get_chart(spreadsheet_id, chart_id).await?;

        // We need to get full chart spec, then modify title
        let spreadsheet = self.get_spreadsheet(spreadsheet_id).await?;

        let current_spec = spreadsheet
            .sheets
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| s.charts)
            .flatten()
            .find(|c| c.chart_id == Some(chart_id))
            .and_then(|c| c.spec)
            .ok_or(Error::ChartNotFound(chart_id))?;

        let mut updated_spec = current_spec;
        updated_spec.title = Some(title.to_string());

        self.update_chart(spreadsheet_id, chart_id, updated_spec)
            .await
    }

    /// Helper to parse a range string into GridRange
    fn parse_to_grid_range(&self, range_str: &str, sheet_id: i32) -> Result<GridRange> {
        let parsed =
            Range::parse(range_str).ok_or_else(|| Error::InvalidRange(range_str.to_string()))?;

        Ok(GridRange {
            sheet_id: Some(sheet_id),
            start_row_index: Some(parsed.start.row_index() as i32),
            end_row_index: parsed.end.as_ref().map(|e| e.row_index() as i32 + 1),
            start_column_index: Some(parsed.start.column_index() as i32),
            end_column_index: parsed.end.as_ref().map(|e| e.column_index() as i32 + 1),
        })
    }

    /// Helper to create chart from spec
    async fn create_chart_from_spec(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        chart_spec: ChartSpec,
        position: Option<ChartPosition>,
    ) -> Result<i32> {
        let pos = position.unwrap_or_default();
        let embedded_position = EmbeddedObjectPosition {
            overlay_position: Some(OverlayPosition {
                anchor_cell: Some(google_sheets4::api::GridCoordinate {
                    sheet_id: Some(sheet_id),
                    row_index: Some(pos.row),
                    column_index: Some(pos.col),
                }),
                offset_x_pixels: Some(pos.offset_x),
                offset_y_pixels: Some(pos.offset_y),
                width_pixels: Some(pos.width),
                height_pixels: Some(pos.height),
            }),
            ..Default::default()
        };

        let request = Request {
            add_chart: Some(AddChartRequest {
                chart: Some(EmbeddedChart {
                    spec: Some(chart_spec),
                    position: Some(embedded_position),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        response
            .replies
            .into_iter()
            .find_map(|r| r.add_chart)
            .and_then(|r| r.chart)
            .and_then(|c| c.chart_id)
            .ok_or_else(|| Error::Other("Failed to get chart ID".into()))
    }
}

/// Chart type options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ChartType {
    Line,
    Bar,
    Column,
    Area,
    Scatter,
    Pie,
    Combo,
    Bubble,
    Candlestick,
    Histogram,
    TreeMap,
    Scorecard,
    Waterfall,
    Org,
}

impl std::fmt::Display for ChartType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChartType::Line => write!(f, "LINE"),
            ChartType::Bar => write!(f, "BAR"),
            ChartType::Column => write!(f, "COLUMN"),
            ChartType::Area => write!(f, "AREA"),
            ChartType::Scatter => write!(f, "SCATTER"),
            ChartType::Pie => write!(f, "PIE"),
            ChartType::Combo => write!(f, "COMBO"),
            ChartType::Bubble => write!(f, "BUBBLE"),
            ChartType::Candlestick => write!(f, "CANDLESTICK"),
            ChartType::Histogram => write!(f, "HISTOGRAM"),
            ChartType::TreeMap => write!(f, "TREEMAP"),
            ChartType::Scorecard => write!(f, "SCORECARD"),
            ChartType::Waterfall => write!(f, "WATERFALL"),
            ChartType::Org => write!(f, "ORG"),
        }
    }
}

impl std::str::FromStr for ChartType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_uppercase().as_str() {
            "LINE" => Ok(ChartType::Line),
            "BAR" => Ok(ChartType::Bar),
            "COLUMN" => Ok(ChartType::Column),
            "AREA" => Ok(ChartType::Area),
            "SCATTER" => Ok(ChartType::Scatter),
            "PIE" => Ok(ChartType::Pie),
            "COMBO" => Ok(ChartType::Combo),
            "BUBBLE" => Ok(ChartType::Bubble),
            "CANDLESTICK" => Ok(ChartType::Candlestick),
            "HISTOGRAM" => Ok(ChartType::Histogram),
            "TREEMAP" => Ok(ChartType::TreeMap),
            "SCORECARD" => Ok(ChartType::Scorecard),
            "WATERFALL" => Ok(ChartType::Waterfall),
            "ORG" => Ok(ChartType::Org),
            _ => Err(Error::InvalidChartType(s.to_string())),
        }
    }
}

/// Chart position and size
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartPosition {
    pub row: i32,
    pub col: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for ChartPosition {
    fn default() -> Self {
        Self {
            row: 0,
            col: 5,
            offset_x: 0,
            offset_y: 0,
            width: 600,
            height: 400,
        }
    }
}

/// Information about a chart
#[derive(Debug, Clone)]
pub struct ChartInfo {
    pub chart_id: i32,
    pub title: Option<String>,
    pub chart_type: Option<String>,
    pub sheet_id: i32,
    pub sheet_name: String,
}

impl ChartInfo {
    fn from_embedded_chart(chart: &EmbeddedChart, sheet_id: i32, sheet_name: &str) -> Self {
        let chart_type = chart.spec.as_ref().and_then(|s| {
            // Check different chart types
            if s.basic_chart.is_some() {
                s.basic_chart.as_ref().and_then(|b| b.chart_type.clone())
            } else if s.bubble_chart.is_some() {
                Some("BUBBLE".to_string())
            } else if s.candlestick_chart.is_some() {
                Some("CANDLESTICK".to_string())
            } else if s.histogram_chart.is_some() {
                Some("HISTOGRAM".to_string())
            } else if s.treemap_chart.is_some() {
                Some("TREEMAP".to_string())
            } else if s.scorecard_chart.is_some() {
                Some("SCORECARD".to_string())
            } else if s.waterfall_chart.is_some() {
                Some("WATERFALL".to_string())
            } else if s.org_chart.is_some() {
                Some("ORG".to_string())
            } else if s.pie_chart.is_some() {
                Some("PIE".to_string())
            } else {
                None
            }
        });

        Self {
            chart_id: chart.chart_id.unwrap_or(0),
            title: chart.spec.as_ref().and_then(|s| s.title.clone()),
            chart_type,
            sheet_id,
            sheet_name: sheet_name.to_string(),
        }
    }
}

/// Full chart configuration for advanced creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartConfig {
    pub chart_type: ChartType,
    pub data_range: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub legend_position: Option<LegendPosition>,
    pub stacked: bool,
    pub three_dimensional: bool,
    pub background_color: Option<String>,
    pub position: Option<ChartPosition>,
    pub series: Vec<SeriesConfig>,
}

impl ChartConfig {
    /// Create a new basic chart config
    #[allow(dead_code)]
    pub fn new(chart_type: ChartType, data_range: &str) -> Self {
        Self {
            chart_type,
            data_range: data_range.to_string(),
            title: None,
            subtitle: None,
            legend_position: None,
            stacked: false,
            three_dimensional: false,
            background_color: None,
            position: None,
            series: Vec::new(),
        }
    }

    /// Convert to Google Sheets ChartSpec
    pub fn to_chart_spec(&self, sheet_id: i32) -> Result<ChartSpec> {
        let parsed_range = Range::parse(&self.data_range)
            .ok_or_else(|| Error::InvalidRange(self.data_range.clone()))?;

        let grid_range = GridRange {
            sheet_id: Some(sheet_id),
            start_row_index: Some(parsed_range.start.row_index() as i32),
            end_row_index: parsed_range.end.as_ref().map(|e| e.row_index() as i32 + 1),
            start_column_index: Some(parsed_range.start.column_index() as i32),
            end_column_index: parsed_range
                .end
                .as_ref()
                .map(|e| e.column_index() as i32 + 1),
        };

        let basic_spec = BasicChartSpec {
            chart_type: Some(self.chart_type.to_string()),
            domains: Some(vec![BasicChartDomain {
                domain: Some(ChartData {
                    source_range: Some(ChartSourceRange {
                        sources: Some(vec![grid_range.clone()]),
                    }),
                    ..Default::default()
                }),
                reversed: None,
            }]),
            series: Some(
                self.series
                    .iter()
                    .map(|s| s.to_basic_chart_series(sheet_id))
                    .collect::<Result<Vec<_>>>()?,
            ),
            legend_position: self.legend_position.as_ref().map(|l| l.to_string()),
            stacked_type: if self.stacked {
                Some("STACKED".to_string())
            } else {
                None
            },
            three_dimensional: Some(self.three_dimensional),
            ..Default::default()
        };

        let background_color = self
            .background_color
            .as_ref()
            .map(|c| parse_hex_color(c))
            .transpose()?;

        Ok(ChartSpec {
            title: self.title.clone(),
            subtitle: self.subtitle.clone(),
            basic_chart: Some(basic_spec),
            background_color,
            background_color_style: None,
            ..Default::default()
        })
    }
}

/// Legend position options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum LegendPosition {
    Bottom,
    Left,
    Right,
    Top,
    None,
}

impl std::fmt::Display for LegendPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LegendPosition::Bottom => write!(f, "BOTTOM_LEGEND"),
            LegendPosition::Left => write!(f, "LEFT_LEGEND"),
            LegendPosition::Right => write!(f, "RIGHT_LEGEND"),
            LegendPosition::Top => write!(f, "TOP_LEGEND"),
            LegendPosition::None => write!(f, "NO_LEGEND"),
        }
    }
}

impl std::str::FromStr for LegendPosition {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_uppercase().as_str() {
            "BOTTOM" | "BOTTOM_LEGEND" => Ok(LegendPosition::Bottom),
            "LEFT" | "LEFT_LEGEND" => Ok(LegendPosition::Left),
            "RIGHT" | "RIGHT_LEGEND" => Ok(LegendPosition::Right),
            "TOP" | "TOP_LEGEND" => Ok(LegendPosition::Top),
            "NONE" | "NO_LEGEND" => Ok(LegendPosition::None),
            _ => Err(Error::Other(format!("Unknown legend position: {}", s))),
        }
    }
}

/// Series configuration for charts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesConfig {
    pub data_range: String,
    pub color: Option<String>,
    pub line_style: Option<String>,
}

impl SeriesConfig {
    fn to_basic_chart_series(&self, sheet_id: i32) -> Result<BasicChartSeries> {
        let parsed = Range::parse(&self.data_range)
            .ok_or_else(|| Error::InvalidRange(self.data_range.clone()))?;

        let grid_range = GridRange {
            sheet_id: Some(sheet_id),
            start_row_index: Some(parsed.start.row_index() as i32),
            end_row_index: parsed.end.as_ref().map(|e| e.row_index() as i32 + 1),
            start_column_index: Some(parsed.start.column_index() as i32),
            end_column_index: parsed.end.as_ref().map(|e| e.column_index() as i32 + 1),
        };

        Ok(BasicChartSeries {
            series: Some(ChartData {
                source_range: Some(ChartSourceRange {
                    sources: Some(vec![grid_range]),
                }),
                ..Default::default()
            }),
            color: self
                .color
                .as_ref()
                .map(|c| parse_hex_color(c))
                .transpose()?,
            ..Default::default()
        })
    }
}

/// Parse a hex color string (e.g., "#FF0000") into a Color
fn parse_hex_color(hex: &str) -> Result<google_sheets4::api::Color> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Err(Error::InvalidColor(hex.to_string()));
    }

    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| Error::InvalidColor(hex.to_string()))?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| Error::InvalidColor(hex.to_string()))?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| Error::InvalidColor(hex.to_string()))?;

    Ok(google_sheets4::api::Color {
        red: Some(r as f32 / 255.0),
        green: Some(g as f32 / 255.0),
        blue: Some(b as f32 / 255.0),
        alpha: Some(1.0),
    })
}
