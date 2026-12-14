//! Formatting commands

use crate::api::formatting::{
    BorderConfig, BorderStyle, BorderStyleType, CellFormatOptions, HorizontalAlignment, MergeType,
    VerticalAlignment, WrapStrategy,
};
use crate::api::types::Color;
use crate::cli::args::{Cli, FormatArgs, FormatCommands};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::print_success;
use crate::config::AppConfig;
use crate::error::{Error, Result};

pub async fn execute(args: FormatArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        FormatCommands::Color { range, bg, fg } => {
            color(&client, &spreadsheet_id, &range, bg, fg).await?;
        }
        FormatCommands::Bold { range, off } => {
            bold(&client, &spreadsheet_id, &range, !off).await?;
        }
        FormatCommands::Italic { range, off } => {
            italic(&client, &spreadsheet_id, &range, !off).await?;
        }
        FormatCommands::Font {
            range,
            family,
            size,
        } => {
            font(&client, &spreadsheet_id, &range, family, size).await?;
        }
        FormatCommands::Align {
            range,
            horizontal,
            vertical,
        } => {
            align(&client, &spreadsheet_id, &range, horizontal, vertical).await?;
        }
        FormatCommands::Number { range, pattern } => {
            number_format(&client, &spreadsheet_id, &range, &pattern).await?;
        }
        FormatCommands::Underline { range, off } => {
            underline(&client, &spreadsheet_id, &range, !off).await?;
        }
        FormatCommands::Strikethrough { range, off } => {
            strikethrough(&client, &spreadsheet_id, &range, !off).await?;
        }
        FormatCommands::Wrap { range, strategy } => {
            wrap(&client, &spreadsheet_id, &range, &strategy).await?;
        }
        FormatCommands::Border {
            range,
            style,
            color,
            all,
            outer,
            top,
            bottom,
            left,
            right,
        } => {
            border(
                &client,
                &spreadsheet_id,
                &range,
                &style,
                color,
                all,
                outer,
                top,
                bottom,
                left,
                right,
            )
            .await?;
        }
        FormatCommands::Merge { range, merge_type } => {
            merge(&client, &spreadsheet_id, &range, &merge_type).await?;
        }
        FormatCommands::Unmerge { range } => {
            unmerge(&client, &spreadsheet_id, &range).await?;
        }
    }

    Ok(())
}

async fn color(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    bg: Option<String>,
    fg: Option<String>,
) -> Result<()> {
    let bg_color = bg.as_ref().map(|c| parse_color(c)).transpose()?;
    let fg_color = fg.as_ref().map(|c| parse_color(c)).transpose()?;

    if bg_color.is_none() && fg_color.is_none() {
        return Err(Error::Usage(
            "At least one of --bg or --fg must be specified".into(),
        ));
    }

    client
        .format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                background_color: bg_color,
                foreground_color: fg_color,
                ..Default::default()
            },
        )
        .await?;

    print_success(&format!("Applied colors to {}", range));
    Ok(())
}

async fn bold(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    bold: bool,
) -> Result<()> {
    client.set_bold(spreadsheet_id, range, bold).await?;
    print_success(&format!(
        "{} bold on {}",
        if bold { "Applied" } else { "Removed" },
        range
    ));
    Ok(())
}

async fn italic(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    italic: bool,
) -> Result<()> {
    client.set_italic(spreadsheet_id, range, italic).await?;
    print_success(&format!(
        "{} italic on {}",
        if italic { "Applied" } else { "Removed" },
        range
    ));
    Ok(())
}

async fn font(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    family: Option<String>,
    size: Option<i32>,
) -> Result<()> {
    if family.is_none() && size.is_none() {
        return Err(Error::Usage(
            "At least one of --family or --size must be specified".into(),
        ));
    }

    client
        .format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                font_family: family.clone(),
                font_size: size,
                ..Default::default()
            },
        )
        .await?;

    let mut desc = Vec::new();
    if let Some(f) = family {
        desc.push(format!("family={}", f));
    }
    if let Some(s) = size {
        desc.push(format!("size={}", s));
    }

    print_success(&format!("Applied font ({}) to {}", desc.join(", "), range));
    Ok(())
}

async fn align(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    horizontal: Option<String>,
    vertical: Option<String>,
) -> Result<()> {
    let h_align = horizontal
        .as_ref()
        .map(|h| parse_h_alignment(h))
        .transpose()?;
    let v_align = vertical
        .as_ref()
        .map(|v| parse_v_alignment(v))
        .transpose()?;

    if h_align.is_none() && v_align.is_none() {
        return Err(Error::Usage(
            "At least one of --horizontal or --vertical must be specified".into(),
        ));
    }

    client
        .format_cells(
            spreadsheet_id,
            range,
            CellFormatOptions {
                horizontal_alignment: h_align,
                vertical_alignment: v_align,
                ..Default::default()
            },
        )
        .await?;

    print_success(&format!("Applied alignment to {}", range));
    Ok(())
}

async fn number_format(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    pattern: &str,
) -> Result<()> {
    client
        .set_number_format(spreadsheet_id, range, pattern)
        .await?;
    print_success(&format!("Applied number format '{}' to {}", pattern, range));
    Ok(())
}

fn parse_color(hex: &str) -> Result<Color> {
    Color::from_hex(hex).ok_or_else(|| Error::InvalidColor(hex.to_string()))
}

fn parse_h_alignment(s: &str) -> Result<HorizontalAlignment> {
    match s.to_lowercase().as_str() {
        "left" => Ok(HorizontalAlignment::Left),
        "center" => Ok(HorizontalAlignment::Center),
        "right" => Ok(HorizontalAlignment::Right),
        _ => Err(Error::Usage(format!(
            "Invalid horizontal alignment: {}. Use left, center, or right",
            s
        ))),
    }
}

fn parse_v_alignment(s: &str) -> Result<VerticalAlignment> {
    match s.to_lowercase().as_str() {
        "top" => Ok(VerticalAlignment::Top),
        "middle" => Ok(VerticalAlignment::Middle),
        "bottom" => Ok(VerticalAlignment::Bottom),
        _ => Err(Error::Usage(format!(
            "Invalid vertical alignment: {}. Use top, middle, or bottom",
            s
        ))),
    }
}

async fn underline(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    underline: bool,
) -> Result<()> {
    client
        .set_underline(spreadsheet_id, range, underline)
        .await?;
    print_success(&format!(
        "{} underline on {}",
        if underline { "Applied" } else { "Removed" },
        range
    ));
    Ok(())
}

async fn strikethrough(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    strikethrough: bool,
) -> Result<()> {
    client
        .set_strikethrough(spreadsheet_id, range, strikethrough)
        .await?;
    print_success(&format!(
        "{} strikethrough on {}",
        if strikethrough { "Applied" } else { "Removed" },
        range
    ));
    Ok(())
}

async fn wrap(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    strategy: &str,
) -> Result<()> {
    let wrap_strategy = parse_wrap_strategy(strategy)?;
    client
        .set_wrap(spreadsheet_id, range, wrap_strategy)
        .await?;
    print_success(&format!(
        "Applied wrap strategy '{}' to {}",
        strategy, range
    ));
    Ok(())
}

fn parse_wrap_strategy(s: &str) -> Result<WrapStrategy> {
    match s.to_lowercase().as_str() {
        "overflow" | "overflow_cell" => Ok(WrapStrategy::OverflowCell),
        "clip" => Ok(WrapStrategy::Clip),
        "wrap" => Ok(WrapStrategy::Wrap),
        _ => Err(Error::Usage(format!(
            "Invalid wrap strategy: {}. Use overflow, clip, or wrap",
            s
        ))),
    }
}

#[allow(clippy::too_many_arguments)]
async fn border(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    style: &str,
    color: Option<String>,
    _all: bool,
    outer: bool,
    top: bool,
    bottom: bool,
    left: bool,
    right: bool,
) -> Result<()> {
    let border_style_type: BorderStyleType = style.parse()?;
    let border_color = color.as_ref().map(|c| parse_color(c)).transpose()?;

    let border_style = BorderStyle {
        style: border_style_type,
        color: border_color,
        width: None,
    };

    let border_config = if outer {
        BorderConfig::outer(border_style)
    } else if top || bottom || left || right {
        BorderConfig {
            top: if top {
                Some(border_style.clone())
            } else {
                None
            },
            bottom: if bottom {
                Some(border_style.clone())
            } else {
                None
            },
            left: if left {
                Some(border_style.clone())
            } else {
                None
            },
            right: if right { Some(border_style) } else { None },
            inner_horizontal: None,
            inner_vertical: None,
        }
    } else {
        // Default to all borders
        BorderConfig::all(border_style)
    };

    client
        .set_borders(spreadsheet_id, range, border_config)
        .await?;
    print_success(&format!("Applied borders to {}", range));
    Ok(())
}

async fn merge(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
    merge_type: &str,
) -> Result<()> {
    let mt: MergeType = merge_type.parse()?;
    client.merge_cells(spreadsheet_id, range, mt).await?;
    print_success(&format!("Merged cells in {}", range));
    Ok(())
}

async fn unmerge(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    range: &str,
) -> Result<()> {
    client.unmerge_cells(spreadsheet_id, range).await?;
    print_success(&format!("Unmerged cells in {}", range));
    Ok(())
}
