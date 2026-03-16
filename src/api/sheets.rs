//! Sheet/tab operations within a spreadsheet

use crate::error::{Error, Result};
use google_sheets4::api::{
    AddProtectedRangeRequest, AddSheetRequest, DeleteProtectedRangeRequest,
    DeleteSheetRequest, DuplicateSheetRequest, GridProperties, GridRange, ProtectedRange,
    Request, SheetProperties, UpdateCellsRequest, UpdateSheetPropertiesRequest,
};
use google_sheets4::FieldMask;

use super::client::SheetsClient;
use super::types::{Color, SheetInfo};

impl SheetsClient {
    /// List all sheets in a spreadsheet
    pub async fn list_sheets(&self, spreadsheet_id: &str) -> Result<Vec<SheetInfo>> {
        let spreadsheet = self.get_spreadsheet(spreadsheet_id).await?;

        let sheets = spreadsheet
            .sheets
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.properties.as_ref())
            .map(SheetInfo::from_properties)
            .collect();

        Ok(sheets)
    }

    /// Get a specific sheet by name
    pub async fn get_sheet_by_name(
        &self,
        spreadsheet_id: &str,
        sheet_name: &str,
    ) -> Result<SheetInfo> {
        let sheets = self.list_sheets(spreadsheet_id).await?;

        sheets
            .into_iter()
            .find(|s| s.title == sheet_name)
            .ok_or_else(|| Error::SheetNotFound(sheet_name.to_string()))
    }

    /// Get a specific sheet by ID
    pub async fn get_sheet_by_id(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<SheetInfo> {
        let sheets = self.list_sheets(spreadsheet_id).await?;

        sheets
            .into_iter()
            .find(|s| s.id == sheet_id)
            .ok_or_else(|| Error::SheetNotFound(format!("ID: {}", sheet_id)))
    }

    /// Create a new sheet
    pub async fn create_sheet(
        &self,
        spreadsheet_id: &str,
        title: &str,
        index: Option<i32>,
    ) -> Result<SheetInfo> {
        let mut properties = SheetProperties {
            title: Some(title.to_string()),
            ..Default::default()
        };

        if let Some(idx) = index {
            properties.index = Some(idx);
        }

        let request = Request {
            add_sheet: Some(AddSheetRequest {
                properties: Some(properties),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        // Extract the new sheet info from the response
        let sheet_props = response
            .replies
            .into_iter()
            .find_map(|r| r.add_sheet)
            .and_then(|r| r.properties)
            .ok_or_else(|| Error::Other("Failed to get new sheet properties".into()))?;

        Ok(SheetInfo::from_properties(&sheet_props))
    }

    /// Delete a sheet by ID
    pub async fn delete_sheet(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<()> {
        let request = Request {
            delete_sheet: Some(DeleteSheetRequest {
                sheet_id: Some(sheet_id),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Delete a sheet by name
    pub async fn delete_sheet_by_name(&self, spreadsheet_id: &str, sheet_name: &str) -> Result<()> {
        let sheet = self.get_sheet_by_name(spreadsheet_id, sheet_name).await?;
        self.delete_sheet(spreadsheet_id, sheet.id).await
    }

    /// Rename a sheet
    pub async fn rename_sheet(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        new_name: &str,
    ) -> Result<()> {
        let request = Request {
            update_sheet_properties: Some(UpdateSheetPropertiesRequest {
                properties: Some(SheetProperties {
                    sheet_id: Some(sheet_id),
                    title: Some(new_name.to_string()),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["title"])),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Rename a sheet by current name
    pub async fn rename_sheet_by_name(
        &self,
        spreadsheet_id: &str,
        old_name: &str,
        new_name: &str,
    ) -> Result<()> {
        let sheet = self.get_sheet_by_name(spreadsheet_id, old_name).await?;
        self.rename_sheet(spreadsheet_id, sheet.id, new_name).await
    }

    /// Duplicate a sheet within the same spreadsheet
    pub async fn duplicate_sheet(
        &self,
        spreadsheet_id: &str,
        source_sheet_id: i32,
        new_name: &str,
        insert_index: Option<i32>,
    ) -> Result<SheetInfo> {
        let request = Request {
            duplicate_sheet: Some(DuplicateSheetRequest {
                source_sheet_id: Some(source_sheet_id),
                new_sheet_name: Some(new_name.to_string()),
                insert_sheet_index: insert_index,
                new_sheet_id: None,
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        let sheet_props = response
            .replies
            .into_iter()
            .find_map(|r| r.duplicate_sheet)
            .and_then(|r| r.properties)
            .ok_or_else(|| Error::Other("Failed to get duplicated sheet properties".into()))?;

        Ok(SheetInfo::from_properties(&sheet_props))
    }

    /// Resize a sheet (change row/column count)
    pub async fn resize_sheet(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        row_count: Option<i32>,
        column_count: Option<i32>,
    ) -> Result<()> {
        let mut grid_properties = GridProperties::default();

        if let Some(rows) = row_count {
            grid_properties.row_count = Some(rows);
        }
        if let Some(cols) = column_count {
            grid_properties.column_count = Some(cols);
        }

        let mut fields: Vec<&str> = Vec::new();
        if row_count.is_some() {
            fields.push("gridProperties.rowCount");
        }
        if column_count.is_some() {
            fields.push("gridProperties.columnCount");
        }

        let request = Request {
            update_sheet_properties: Some(UpdateSheetPropertiesRequest {
                properties: Some(SheetProperties {
                    sheet_id: Some(sheet_id),
                    grid_properties: Some(grid_properties),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&fields)),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Freeze rows/columns
    pub async fn freeze_cells(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        frozen_rows: Option<i32>,
        frozen_columns: Option<i32>,
    ) -> Result<()> {
        let mut grid_properties = GridProperties::default();
        let mut fields: Vec<&str> = Vec::new();

        if let Some(rows) = frozen_rows {
            grid_properties.frozen_row_count = Some(rows);
            fields.push("gridProperties.frozenRowCount");
        }
        if let Some(cols) = frozen_columns {
            grid_properties.frozen_column_count = Some(cols);
            fields.push("gridProperties.frozenColumnCount");
        }

        let request = Request {
            update_sheet_properties: Some(UpdateSheetPropertiesRequest {
                properties: Some(SheetProperties {
                    sheet_id: Some(sheet_id),
                    grid_properties: Some(grid_properties),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&fields)),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Set tab color
    pub async fn set_tab_color(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        color: Color,
    ) -> Result<()> {
        let request = Request {
            update_sheet_properties: Some(UpdateSheetPropertiesRequest {
                properties: Some(SheetProperties {
                    sheet_id: Some(sheet_id),
                    tab_color: Some(color.to_api_color()),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["tabColor"])),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Clear tab color
    pub async fn clear_tab_color(&self, spreadsheet_id: &str, sheet_id: i32) -> Result<()> {
        let request = Request {
            update_sheet_properties: Some(UpdateSheetPropertiesRequest {
                properties: Some(SheetProperties {
                    sheet_id: Some(sheet_id),
                    tab_color: Some(google_sheets4::api::Color {
                        red: None,
                        green: None,
                        blue: None,
                        alpha: None,
                    }),
                    ..Default::default()
                }),
                fields: Some(FieldMask::new(&["tabColor"])),
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }

    /// Protect a sheet
    pub async fn protect_sheet(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        description: Option<String>,
        warning_only: bool,
    ) -> Result<i32> {
        let request = Request {
            add_protected_range: Some(AddProtectedRangeRequest {
                protected_range: Some(ProtectedRange {
                    range: Some(GridRange {
                        sheet_id: Some(sheet_id),
                        start_row_index: None,
                        end_row_index: None,
                        start_column_index: None,
                        end_column_index: None,
                    }),
                    description,
                    warning_only: Some(warning_only),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let response = self.batch_update(spreadsheet_id, vec![request]).await?;

        let protected_range_id = response
            .replies
            .into_iter()
            .find_map(|r| r.add_protected_range)
            .and_then(|r| r.protected_range)
            .and_then(|r| r.protected_range_id)
            .ok_or_else(|| Error::Other("Failed to get protected range ID".into()))?;

        Ok(protected_range_id)
    }

    /// Clear sheet contents (all, format only, or values only)
    pub async fn clear_sheet(
        &self,
        spreadsheet_id: &str,
        sheet_id: i32,
        format_only: bool,
        values_only: bool,
    ) -> Result<()> {
        // Get sheet info to know the dimensions
        let sheet = self.get_sheet_by_id(spreadsheet_id, sheet_id).await?;

        let range = GridRange {
            sheet_id: Some(sheet_id),
            start_row_index: Some(0),
            end_row_index: Some(sheet.row_count),
            start_column_index: Some(0),
            end_column_index: Some(sheet.column_count),
        };

        let fields = if format_only {
            "userEnteredFormat"
        } else if values_only {
            "userEnteredValue"
        } else {
            "userEnteredValue,userEnteredFormat"
        };

        let request = Request {
            update_cells: Some(UpdateCellsRequest {
                range: Some(range),
                rows: Some(vec![]), // Empty rows clears the range
                fields: Some(FieldMask::new(&[fields])),
                ..Default::default()
            }),
            ..Default::default()
        };

        self.batch_update(spreadsheet_id, vec![request]).await?;
        Ok(())
    }
}
