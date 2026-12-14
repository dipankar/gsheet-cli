//! Common types for the Google Sheets API

use serde::{Deserialize, Serialize};

/// Represents a cell reference (e.g., "A1", "B2")
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellRef {
    pub column: String,
    pub row: u32,
}

impl CellRef {
    /// Parse a cell reference string (e.g., "A1", "AA10", "$B$2")
    pub fn parse(s: &str) -> Option<Self> {
        let s: String = s.trim().chars().filter(|c| *c != '$').collect();
        let col_end = s
            .char_indices()
            .find(|(_, c)| !c.is_ascii_alphabetic())
            .map(|(i, _)| i)
            .unwrap_or(s.len());

        // Sheets allows at most 18,278 columns (ZZZ); also guards against overflow.
        if col_end == 0 || col_end > 3 {
            return None;
        }

        let column = s[..col_end].to_uppercase();
        let row: u32 = s[col_end..].parse().ok()?;

        if row == 0 {
            return None;
        }

        Some(Self { column, row })
    }

    /// Convert column letters to 0-based index (A=0, B=1, ..., Z=25, AA=26)
    pub fn column_index(&self) -> u32 {
        let mut result = 0u32;
        for c in self.column.chars() {
            result = result * 26 + (c as u32 - 'A' as u32 + 1);
        }
        result - 1
    }

    /// Convert 0-based column index to letters
    pub fn index_to_column(mut index: u32) -> String {
        let mut result = String::new();
        loop {
            result.insert(0, (b'A' + (index % 26) as u8) as char);
            if index < 26 {
                break;
            }
            index = index / 26 - 1;
        }
        result
    }

    /// Row as 0-based index
    pub fn row_index(&self) -> u32 {
        self.row - 1
    }
}

impl std::fmt::Display for CellRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.column, self.row)
    }
}

/// Represents a range (e.g., "A1:B10", "Sheet1!A1:C5")
#[derive(Debug, Clone)]
pub struct Range {
    pub sheet: Option<String>,
    pub start: CellRef,
    pub end: Option<CellRef>,
}

impl Range {
    /// Parse a range string
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();

        // The sheet prefix ends at the last '!' (sheet names may contain '!').
        let (sheet, range_part) = if let Some(pos) = s.rfind('!') {
            let raw = s[..pos].trim();
            let sheet_name = if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
                raw[1..raw.len() - 1].replace("''", "'")
            } else {
                raw.to_string()
            };
            if sheet_name.is_empty() {
                return None;
            }
            (Some(sheet_name), &s[pos + 1..])
        } else {
            (None, s)
        };

        // Check for range separator
        if let Some(pos) = range_part.find(':') {
            let a = CellRef::parse(&range_part[..pos])?;
            let b = CellRef::parse(&range_part[pos + 1..])?;
            // Normalise reversed ranges such as "C5:A1" to "A1:C5".
            let (c1, c2) = (a.column_index(), b.column_index());
            let start = CellRef {
                column: CellRef::index_to_column(c1.min(c2)),
                row: a.row.min(b.row),
            };
            let end = CellRef {
                column: CellRef::index_to_column(c1.max(c2)),
                row: a.row.max(b.row),
            };
            Some(Self {
                sheet,
                start,
                end: Some(end),
            })
        } else {
            let start = CellRef::parse(range_part)?;
            Some(Self {
                sheet,
                start,
                end: None,
            })
        }
    }

    /// Convert to A1 notation
    pub fn to_a1_notation(&self) -> String {
        let range_str = match &self.end {
            Some(end) => format!("{}:{}", self.start, end),
            None => self.start.to_string(),
        };

        match &self.sheet {
            Some(sheet) => {
                if sheet.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    format!("{}!{}", sheet, range_str)
                } else {
                    format!("'{}'!{}", sheet.replace('\'', "''"), range_str)
                }
            }
            None => range_str,
        }
    }
}

impl std::fmt::Display for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_a1_notation())
    }
}

/// RGB color
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

#[allow(dead_code)]
impl Color {
    pub fn new(red: f32, green: f32, blue: f32) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: 1.0,
        }
    }

    /// Parse a hex color string (e.g., "#FF0000" or "FF0000")
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');

        if hex.len() != 6 {
            return None;
        }

        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

        Some(Self {
            red: r as f32 / 255.0,
            green: g as f32 / 255.0,
            blue: b as f32 / 255.0,
            alpha: 1.0,
        })
    }

    /// Convert to hex string
    pub fn to_hex(self) -> String {
        format!(
            "#{:02X}{:02X}{:02X}",
            (self.red * 255.0) as u8,
            (self.green * 255.0) as u8,
            (self.blue * 255.0) as u8
        )
    }

    /// Convert to Google Sheets API Color
    pub fn to_api_color(self) -> google_sheets4::api::Color {
        google_sheets4::api::Color {
            red: Some(self.red),
            green: Some(self.green),
            blue: Some(self.blue),
            alpha: Some(self.alpha),
        }
    }
}

/// Sheet information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetInfo {
    pub id: i32,
    pub title: String,
    pub index: i32,
    pub sheet_type: String,
    pub row_count: i32,
    pub column_count: i32,
    pub frozen_row_count: i32,
    pub frozen_column_count: i32,
}

impl SheetInfo {
    /// Create from Google Sheets API SheetProperties
    pub fn from_properties(props: &google_sheets4::api::SheetProperties) -> Self {
        let grid_props = props.grid_properties.as_ref();

        Self {
            id: props.sheet_id.unwrap_or(0),
            title: props.title.clone().unwrap_or_default(),
            index: props.index.unwrap_or(0),
            sheet_type: props
                .sheet_type
                .clone()
                .unwrap_or_else(|| "GRID".to_string()),
            row_count: grid_props.and_then(|g| g.row_count).unwrap_or(1000),
            column_count: grid_props.and_then(|g| g.column_count).unwrap_or(26),
            frozen_row_count: grid_props.and_then(|g| g.frozen_row_count).unwrap_or(0),
            frozen_column_count: grid_props.and_then(|g| g.frozen_column_count).unwrap_or(0),
        }
    }
}

/// Spreadsheet information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpreadsheetInfo {
    pub id: String,
    pub title: String,
    pub locale: Option<String>,
    pub time_zone: Option<String>,
    pub sheets: Vec<SheetInfo>,
}

impl SpreadsheetInfo {
    /// Create from Google Sheets API Spreadsheet
    pub fn from_spreadsheet(spreadsheet: &google_sheets4::api::Spreadsheet) -> Self {
        let props = spreadsheet.properties.as_ref();

        let sheets = spreadsheet
            .sheets
            .as_ref()
            .map(|sheets| {
                sheets
                    .iter()
                    .filter_map(|s| s.properties.as_ref())
                    .map(SheetInfo::from_properties)
                    .collect()
            })
            .unwrap_or_default();

        Self {
            id: spreadsheet.spreadsheet_id.clone().unwrap_or_default(),
            title: props.and_then(|p| p.title.clone()).unwrap_or_default(),
            locale: props.and_then(|p| p.locale.clone()),
            time_zone: props.and_then(|p| p.time_zone.clone()),
            sheets,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // CellRef tests
    #[test]
    fn test_cell_ref_parse() {
        let cell = CellRef::parse("A1").unwrap();
        assert_eq!(cell.column, "A");
        assert_eq!(cell.row, 1);
        assert_eq!(cell.column_index(), 0);

        let cell = CellRef::parse("Z26").unwrap();
        assert_eq!(cell.column, "Z");
        assert_eq!(cell.row, 26);
        assert_eq!(cell.column_index(), 25);

        let cell = CellRef::parse("AA1").unwrap();
        assert_eq!(cell.column, "AA");
        assert_eq!(cell.row, 1);
        assert_eq!(cell.column_index(), 26);
    }

    #[test]
    fn test_cell_ref_parse_lowercase() {
        let cell = CellRef::parse("a1").unwrap();
        assert_eq!(cell.column, "A");
        assert_eq!(cell.row, 1);
    }

    #[test]
    fn test_cell_ref_parse_invalid() {
        assert!(CellRef::parse("").is_none());
        assert!(CellRef::parse("1A").is_none()); // number before letter
        assert!(CellRef::parse("A0").is_none()); // row 0 invalid
        assert!(CellRef::parse("A").is_none()); // missing row
        assert!(CellRef::parse("123").is_none()); // no column
    }

    #[test]
    fn test_cell_ref_display() {
        let cell = CellRef::parse("B5").unwrap();
        assert_eq!(cell.to_string(), "B5");
    }

    #[test]
    fn test_cell_ref_row_index() {
        let cell = CellRef::parse("A1").unwrap();
        assert_eq!(cell.row_index(), 0);

        let cell = CellRef::parse("A10").unwrap();
        assert_eq!(cell.row_index(), 9);
    }

    #[test]
    fn test_index_to_column() {
        assert_eq!(CellRef::index_to_column(0), "A");
        assert_eq!(CellRef::index_to_column(25), "Z");
        assert_eq!(CellRef::index_to_column(26), "AA");
        assert_eq!(CellRef::index_to_column(27), "AB");
        assert_eq!(CellRef::index_to_column(51), "AZ");
        assert_eq!(CellRef::index_to_column(52), "BA");
        assert_eq!(CellRef::index_to_column(701), "ZZ");
        assert_eq!(CellRef::index_to_column(702), "AAA");
    }

    #[test]
    fn test_column_index_roundtrip() {
        for i in 0..100 {
            let col = CellRef::index_to_column(i);
            let cell = CellRef::parse(&format!("{}1", col)).unwrap();
            assert_eq!(cell.column_index(), i);
        }
    }

    // Range tests
    #[test]
    fn test_range_parse() {
        let range = Range::parse("A1:B10").unwrap();
        assert!(range.sheet.is_none());
        assert_eq!(range.start.to_string(), "A1");
        assert_eq!(range.end.unwrap().to_string(), "B10");

        let range = Range::parse("Sheet1!A1:C5").unwrap();
        assert_eq!(range.sheet.unwrap(), "Sheet1");

        let range = Range::parse("'Sheet Name'!A1").unwrap();
        assert_eq!(range.sheet.unwrap(), "Sheet Name");
    }

    #[test]
    fn test_range_parse_single_cell() {
        let range = Range::parse("A1").unwrap();
        assert!(range.sheet.is_none());
        assert_eq!(range.start.to_string(), "A1");
        assert!(range.end.is_none());
    }

    #[test]
    fn test_range_parse_with_spaces() {
        let range = Range::parse("  A1:B2  ").unwrap();
        assert_eq!(range.start.to_string(), "A1");
        assert_eq!(range.end.unwrap().to_string(), "B2");
    }

    #[test]
    fn test_range_to_a1_notation() {
        let range = Range::parse("A1:B2").unwrap();
        assert_eq!(range.to_a1_notation(), "A1:B2");

        let range = Range::parse("Sheet1!A1:B2").unwrap();
        assert_eq!(range.to_a1_notation(), "Sheet1!A1:B2");

        let range = Range::parse("'My Sheet'!A1").unwrap();
        assert_eq!(range.to_a1_notation(), "'My Sheet'!A1");
    }

    #[test]
    fn test_range_parse_quoted_sheet_with_specials() {
        let r = Range::parse("'It''s Q1!'!B2:C3").unwrap();
        assert_eq!(r.sheet.as_deref(), Some("It's Q1!"));
        assert_eq!(r.start.to_string(), "B2");
        assert_eq!(r.to_a1_notation(), "'It''s Q1!'!B2:C3");
    }

    #[test]
    fn test_range_parse_reversed_and_absolute() {
        let r = Range::parse("$C$5:A1").unwrap();
        assert_eq!(r.start.to_string(), "A1");
        assert_eq!(r.end.unwrap().to_string(), "C5");
    }

    #[test]
    fn test_cell_ref_rejects_overlong_column() {
        assert!(CellRef::parse("ZZZZZZZZ1").is_none());
        assert!(CellRef::parse("ZZZ1").is_some());
    }

    #[test]
    fn test_range_display() {
        let range = Range::parse("Sheet1!A1:B10").unwrap();
        assert_eq!(range.to_string(), "Sheet1!A1:B10");
    }

    // Color tests
    #[test]
    fn test_color_from_hex() {
        let color = Color::from_hex("#FF0000").unwrap();
        assert!((color.red - 1.0).abs() < 0.01);
        assert!((color.green - 0.0).abs() < 0.01);
        assert!((color.blue - 0.0).abs() < 0.01);

        let color = Color::from_hex("00FF00").unwrap();
        assert!((color.green - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_color_from_hex_blue() {
        let color = Color::from_hex("#0000FF").unwrap();
        assert!((color.red - 0.0).abs() < 0.01);
        assert!((color.green - 0.0).abs() < 0.01);
        assert!((color.blue - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_color_from_hex_invalid() {
        assert!(Color::from_hex("").is_none());
        assert!(Color::from_hex("#FFF").is_none()); // too short
        assert!(Color::from_hex("#FFFFFFF").is_none()); // too long
        assert!(Color::from_hex("#GGGGGG").is_none()); // invalid chars
    }

    #[test]
    fn test_color_to_hex() {
        let color = Color::new(1.0, 0.0, 0.0);
        assert_eq!(color.to_hex(), "#FF0000");

        let color = Color::new(0.0, 1.0, 0.0);
        assert_eq!(color.to_hex(), "#00FF00");

        let color = Color::new(0.0, 0.0, 1.0);
        assert_eq!(color.to_hex(), "#0000FF");
    }

    #[test]
    fn test_color_roundtrip() {
        let original = "#AB12CD";
        let color = Color::from_hex(original).unwrap();
        assert_eq!(color.to_hex(), original);
    }

    #[test]
    fn test_color_new() {
        let color = Color::new(0.5, 0.25, 0.75);
        assert!((color.red - 0.5).abs() < 0.01);
        assert!((color.green - 0.25).abs() < 0.01);
        assert!((color.blue - 0.75).abs() < 0.01);
        assert!((color.alpha - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_color_to_api_color() {
        let color = Color::new(0.5, 0.25, 0.75);
        let api_color = color.to_api_color();
        assert_eq!(api_color.red, Some(0.5));
        assert_eq!(api_color.green, Some(0.25));
        assert_eq!(api_color.blue, Some(0.75));
        assert_eq!(api_color.alpha, Some(1.0));
    }
}
