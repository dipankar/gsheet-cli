//! Chart commands

use crate::api::charts::{ChartConfig, ChartPosition, ChartType, LegendPosition};
use crate::cli::args::{ChartArgs, ChartCommands, Cli};
use crate::cli::commands::{create_client, get_spreadsheet_id};
use crate::cli::output::{format_charts_table, print_success};
use crate::config::{AppConfig, OutputFormat};
use crate::error::Result;

pub async fn execute(args: ChartArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let client = create_client(&config).await?;
    let spreadsheet_id = get_spreadsheet_id(cli, &config)?;

    match args.command {
        ChartCommands::List => {
            list(&client, &spreadsheet_id, cli.output).await?;
        }
        ChartCommands::Get { id } => {
            get(&client, &spreadsheet_id, id, cli.output).await?;
        }
        ChartCommands::Create {
            chart_type,
            data,
            title,
            subtitle,
            sheet,
            legend,
            stacked,
            three_d,
            background_color,
            from_json,
        } => {
            if let Some(json_path) = from_json {
                create_from_json(&client, &spreadsheet_id, &json_path, sheet).await?;
            } else {
                create(
                    &client,
                    &spreadsheet_id,
                    &chart_type,
                    &data,
                    title,
                    subtitle,
                    sheet,
                    legend,
                    stacked,
                    three_d,
                    background_color,
                )
                .await?;
            }
        }
        ChartCommands::Update {
            id,
            title,
            from_json,
        } => {
            if let Some(json_path) = from_json {
                update_from_json(&client, &spreadsheet_id, id, &json_path).await?;
            } else if let Some(new_title) = title {
                update_title(&client, &spreadsheet_id, id, &new_title).await?;
            } else {
                println!("No updates specified. Use --title or --from-json");
            }
        }
        ChartCommands::Move {
            id,
            row,
            col,
            width,
            height,
            sheet,
        } => {
            move_chart(&client, &spreadsheet_id, id, row, col, width, height, sheet).await?;
        }
        ChartCommands::Delete { id } => {
            delete(&client, &spreadsheet_id, id).await?;
        }
        ChartCommands::Bubble {
            x_data,
            y_data,
            sizes,
            series,
            title,
            sheet,
        } => {
            create_bubble(
                &client,
                &spreadsheet_id,
                &x_data,
                &y_data,
                sizes,
                series,
                title,
                sheet,
            )
            .await?;
        }
        ChartCommands::Candlestick { data, title, sheet } => {
            create_candlestick(&client, &spreadsheet_id, &data, title, sheet).await?;
        }
        ChartCommands::Scorecard {
            value,
            baseline,
            title,
            sheet,
        } => {
            create_scorecard(&client, &spreadsheet_id, &value, baseline, title, sheet).await?;
        }
        ChartCommands::Histogram {
            data,
            bucket_size,
            title,
            sheet,
        } => {
            create_histogram(&client, &spreadsheet_id, &data, bucket_size, title, sheet).await?;
        }
        ChartCommands::Treemap {
            labels,
            sizes,
            parents,
            colors,
            title,
            sheet,
        } => {
            create_treemap(
                &client,
                &spreadsheet_id,
                &labels,
                &sizes,
                parents,
                colors,
                title,
                sheet,
            )
            .await?;
        }
        ChartCommands::Waterfall { data, title, sheet } => {
            create_waterfall(&client, &spreadsheet_id, &data, title, sheet).await?;
        }
        ChartCommands::Org {
            labels,
            parents,
            tooltips,
            title,
            sheet,
        } => {
            create_org(
                &client,
                &spreadsheet_id,
                &labels,
                parents,
                tooltips,
                title,
                sheet,
            )
            .await?;
        }
    }

    Ok(())
}

async fn list(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    output: OutputFormat,
) -> Result<()> {
    let charts = client.list_charts(spreadsheet_id).await?;

    match output {
        OutputFormat::Json => {
            let json_charts: Vec<_> = charts
                .iter()
                .map(|c| {
                    serde_json::json!({
                        "id": c.chart_id,
                        "title": c.title,
                        "type": c.chart_type,
                        "sheet": c.sheet_name
                    })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&json_charts)?);
        }
        _ => {
            if charts.is_empty() {
                println!("No charts found");
            } else {
                println!("{}", format_charts_table(&charts));
            }
        }
    }

    Ok(())
}

async fn get(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    id: i32,
    output: OutputFormat,
) -> Result<()> {
    let chart = client.get_chart(spreadsheet_id, id).await?;

    match output {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "id": chart.chart_id,
                    "title": chart.title,
                    "type": chart.chart_type,
                    "sheet_id": chart.sheet_id,
                    "sheet": chart.sheet_name
                }))?
            );
        }
        _ => {
            println!("Chart ID: {}", chart.chart_id);
            println!("Title:    {}", chart.title.as_deref().unwrap_or("-"));
            println!("Type:     {}", chart.chart_type.as_deref().unwrap_or("-"));
            println!("Sheet:    {} (ID: {})", chart.sheet_name, chart.sheet_id);
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn create(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    chart_type: &str,
    data: &str,
    title: Option<String>,
    subtitle: Option<String>,
    sheet: Option<String>,
    legend: Option<String>,
    stacked: bool,
    three_d: bool,
    background_color: Option<String>,
) -> Result<()> {
    let ct: ChartType = chart_type.parse()?;

    // Get sheet ID
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let legend_pos = legend
        .as_ref()
        .map(|l| l.parse::<LegendPosition>())
        .transpose()?;

    let config = ChartConfig {
        chart_type: ct,
        data_range: data.to_string(),
        title,
        subtitle,
        legend_position: legend_pos,
        stacked,
        three_dimensional: three_d,
        background_color,
        position: None,
        series: Vec::new(),
    };

    let chart_id = client
        .create_chart_advanced(spreadsheet_id, sheet_id, config)
        .await?;

    print_success(&format!(
        "Created {} chart with ID {}",
        chart_type, chart_id
    ));
    Ok(())
}

async fn create_from_json(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    json_path: &std::path::Path,
    sheet: Option<String>,
) -> Result<()> {
    let content = std::fs::read_to_string(json_path)?;
    let config: ChartConfig = serde_json::from_str(&content)?;

    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_chart_advanced(spreadsheet_id, sheet_id, config)
        .await?;

    print_success(&format!("Created chart with ID {}", chart_id));
    Ok(())
}

async fn update_title(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    id: i32,
    title: &str,
) -> Result<()> {
    client.update_chart_title(spreadsheet_id, id, title).await?;
    print_success(&format!("Updated chart {} title to: {}", id, title));
    Ok(())
}

async fn update_from_json(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    id: i32,
    json_path: &std::path::Path,
) -> Result<()> {
    // Read and parse the JSON config
    let content = std::fs::read_to_string(json_path)?;
    let config: ChartConfig = serde_json::from_str(&content)?;

    // Get the current chart to find its sheet_id
    let chart_info = client.get_chart(spreadsheet_id, id).await?;
    let sheet_id = chart_info.sheet_id;

    // Convert config to ChartSpec
    let chart_spec = config.to_chart_spec(sheet_id)?;

    // Update the chart
    client.update_chart(spreadsheet_id, id, chart_spec).await?;

    print_success(&format!(
        "Updated chart {} from {}",
        id,
        json_path.display()
    ));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn move_chart(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    id: i32,
    row: i32,
    col: i32,
    width: Option<i32>,
    height: Option<i32>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let position = ChartPosition {
        row,
        col,
        offset_x: 0,
        offset_y: 0,
        width: width.unwrap_or(600),
        height: height.unwrap_or(400),
    };

    client
        .move_chart(spreadsheet_id, id, sheet_id, position)
        .await?;

    print_success(&format!("Moved chart {} to row {}, col {}", id, row, col));
    Ok(())
}

async fn delete(client: &crate::api::SheetsClient, spreadsheet_id: &str, id: i32) -> Result<()> {
    client.delete_chart(spreadsheet_id, id).await?;
    print_success(&format!("Deleted chart {}", id));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn create_bubble(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    x_data: &str,
    y_data: &str,
    sizes: Option<String>,
    series: Option<String>,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_bubble_chart(
            spreadsheet_id,
            sheet_id,
            x_data,
            y_data,
            series.as_deref(),
            sizes.as_deref(),
            title.as_deref(),
            None,
        )
        .await?;

    print_success(&format!("Created bubble chart with ID {}", chart_id));
    Ok(())
}

async fn create_candlestick(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    data: &str,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_candlestick_chart(spreadsheet_id, sheet_id, data, title.as_deref(), None)
        .await?;

    print_success(&format!("Created candlestick chart with ID {}", chart_id));
    Ok(())
}

async fn create_scorecard(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    value: &str,
    baseline: Option<String>,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_scorecard_chart(
            spreadsheet_id,
            sheet_id,
            value,
            baseline.as_deref(),
            title.as_deref(),
            None,
        )
        .await?;

    print_success(&format!("Created scorecard chart with ID {}", chart_id));
    Ok(())
}

async fn create_histogram(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    data: &str,
    bucket_size: Option<f64>,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_histogram_chart(
            spreadsheet_id,
            sheet_id,
            data,
            bucket_size,
            title.as_deref(),
            None,
        )
        .await?;

    print_success(&format!("Created histogram chart with ID {}", chart_id));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn create_treemap(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    labels: &str,
    sizes: &str,
    parents: Option<String>,
    colors: Option<String>,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_treemap_chart(
            spreadsheet_id,
            sheet_id,
            labels,
            parents.as_deref(),
            sizes,
            colors.as_deref(),
            title.as_deref(),
            None,
        )
        .await?;

    print_success(&format!("Created treemap chart with ID {}", chart_id));
    Ok(())
}

async fn create_waterfall(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    data: &str,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_waterfall_chart(spreadsheet_id, sheet_id, data, title.as_deref(), None)
        .await?;

    print_success(&format!("Created waterfall chart with ID {}", chart_id));
    Ok(())
}

async fn create_org(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    labels: &str,
    parents: Option<String>,
    tooltips: Option<String>,
    title: Option<String>,
    sheet: Option<String>,
) -> Result<()> {
    let sheet_id = get_sheet_id(client, spreadsheet_id, sheet.as_deref()).await?;

    let chart_id = client
        .create_org_chart(
            spreadsheet_id,
            sheet_id,
            labels,
            parents.as_deref(),
            tooltips.as_deref(),
            title.as_deref(),
            None,
        )
        .await?;

    print_success(&format!("Created org chart with ID {}", chart_id));
    Ok(())
}

/// Helper to get sheet ID from name or use first sheet
async fn get_sheet_id(
    client: &crate::api::SheetsClient,
    spreadsheet_id: &str,
    sheet_name: Option<&str>,
) -> Result<i32> {
    if let Some(name) = sheet_name {
        let s = client.get_sheet_by_name(spreadsheet_id, name).await?;
        Ok(s.id)
    } else {
        let sheets = client.list_sheets(spreadsheet_id).await?;
        Ok(sheets.first().map(|s| s.id).unwrap_or(0))
    }
}
