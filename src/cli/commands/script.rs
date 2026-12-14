//! Apps Script project management commands

use crate::api::script::{ScriptClient, ScriptFile, ScriptFileType};
use crate::auth::AuthManager;
use crate::cli::args::{Cli, DeployCommands, ScriptArgs, ScriptCommands, VersionCommands};
use crate::cli::output::print_success;
use crate::config::{AppConfig, OutputFormat};
use crate::error::Result;
use std::path::Path;

pub async fn execute(args: ScriptArgs, cli: &Cli) -> Result<()> {
    let config = AppConfig::load(cli.config.as_ref())?;
    let auth = AuthManager::from_config(&config.auth).await?;
    let script_client = ScriptClient::new(&auth)?;

    match args.command {
        ScriptCommands::Run {
            script_id,
            function,
            args: fn_args,
            dev_mode,
        } => {
            run_function(
                &script_client,
                &script_id,
                &function,
                fn_args,
                dev_mode,
                cli.output,
            )
            .await?;
        }
        ScriptCommands::Create { title, parent_id } => {
            create_project(&script_client, &title, parent_id.as_deref(), cli.output).await?;
        }
        ScriptCommands::Get { script_id } => {
            get_project(&script_client, &script_id, cli.output).await?;
        }
        ScriptCommands::Content { script_id, version } => {
            get_content(&script_client, &script_id, version, cli.output).await?;
        }
        ScriptCommands::Push { script_id, file } => {
            push_content(&script_client, &script_id, &file, cli.output).await?;
        }
        ScriptCommands::Functions { script_id } => {
            list_functions(&script_client, &script_id, cli.output).await?;
        }
        ScriptCommands::Version(version_cmd) => {
            handle_version_command(&script_client, version_cmd, cli.output).await?;
        }
        ScriptCommands::Deploy(deploy_cmd) => {
            handle_deploy_command(&script_client, deploy_cmd, cli.output).await?;
        }
        ScriptCommands::Metrics { script_id } => {
            get_metrics(&script_client, &script_id, cli.output).await?;
        }
        ScriptCommands::Processes { script_id } => {
            list_processes(&script_client, script_id.as_deref(), cli.output).await?;
        }
    }

    Ok(())
}

async fn run_function(
    client: &ScriptClient,
    script_id: &str,
    function: &str,
    args: Option<String>,
    dev_mode: bool,
    output: OutputFormat,
) -> Result<()> {
    let params: Vec<serde_json::Value> = match args {
        Some(json_str) => serde_json::from_str(&json_str)?,
        None => Vec::new(),
    };

    if !matches!(output, OutputFormat::Json) {
        println!("Executing function: {} (dev_mode: {})", function, dev_mode);
    }

    let result = client
        .run_function(script_id, function, params, dev_mode)
        .await?;

    match output {
        OutputFormat::Json => {
            if let Some(value) = result.as_json() {
                println!("{}", serde_json::to_string_pretty(&value)?);
            } else {
                println!("null");
            }
        }
        _ => {
            if let Some(value) = result.as_string() {
                print_success(&format!("Result: {}", value));
            } else {
                print_success("Function executed successfully (no return value)");
            }
        }
    }

    Ok(())
}

async fn create_project(
    client: &ScriptClient,
    title: &str,
    parent_id: Option<&str>,
    output: OutputFormat,
) -> Result<()> {
    let project = client.create_project(title, parent_id).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&project)?);
        }
        _ => {
            println!("Created script project:");
            println!("  Script ID: {}", project.script_id);
            println!("  Title:     {}", project.title);
            if let Some(parent) = &project.parent_id {
                println!("  Parent ID: {}", parent);
            }
            print_success("Project created successfully");
        }
    }

    Ok(())
}

async fn get_project(client: &ScriptClient, script_id: &str, output: OutputFormat) -> Result<()> {
    let project = client.get_project(script_id).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&project)?);
        }
        _ => {
            println!("Script Project:");
            println!("  Script ID:   {}", project.script_id);
            println!("  Title:       {}", project.title);
            if let Some(parent) = &project.parent_id {
                println!("  Parent ID:   {}", parent);
            }
            if let Some(created) = &project.create_time {
                println!("  Created:     {}", created);
            }
            if let Some(updated) = &project.update_time {
                println!("  Updated:     {}", updated);
            }
        }
    }

    Ok(())
}

async fn get_content(
    client: &ScriptClient,
    script_id: &str,
    version: Option<i32>,
    output: OutputFormat,
) -> Result<()> {
    let files = client.get_content(script_id, version).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&files)?);
        }
        _ => {
            if files.is_empty() {
                println!("No files in project");
                return Ok(());
            }

            for file in &files {
                println!("=== {} ({}) ===", file.name, file.file_type);
                if !file.functions.is_empty() {
                    println!("Functions: {}", file.functions.join(", "));
                }
                println!("{}", file.source);
                println!();
            }
            println!("Total files: {}", files.len());
        }
    }

    Ok(())
}

async fn push_content(
    client: &ScriptClient,
    script_id: &str,
    file_path: &Path,
    output: OutputFormat,
) -> Result<()> {
    // Read the JSON file containing script files
    let content = std::fs::read_to_string(file_path)?;
    let files: Vec<ScriptFileInput> = serde_json::from_str(&content)?;

    // Convert to ScriptFile
    let script_files: Vec<ScriptFile> = files
        .into_iter()
        .map(|f| ScriptFile {
            name: f.name,
            file_type: match f.file_type.to_uppercase().as_str() {
                "HTML" => ScriptFileType::Html,
                "JSON" => ScriptFileType::Json,
                _ => ScriptFileType::ServerJs,
            },
            source: f.source,
            functions: Vec::new(),
        })
        .collect();

    let file_count = script_files.len();
    client.update_content(script_id, script_files).await?;

    match output {
        OutputFormat::Json => {
            println!(r#"{{"status": "success", "files_pushed": {}}}"#, file_count);
        }
        _ => {
            print_success(&format!("Pushed {} file(s) to project", file_count));
        }
    }

    Ok(())
}

/// Input format for script files JSON
#[derive(serde::Deserialize)]
struct ScriptFileInput {
    name: String,
    #[serde(rename = "type", default = "default_file_type")]
    file_type: String,
    source: String,
}

fn default_file_type() -> String {
    "SERVER_JS".to_string()
}

async fn list_functions(
    client: &ScriptClient,
    script_id: &str,
    output: OutputFormat,
) -> Result<()> {
    let functions = client.list_functions(script_id).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&functions)?);
        }
        _ => {
            if functions.is_empty() {
                println!("No functions found in project");
                return Ok(());
            }

            println!("{:<30} FILE", "FUNCTION");
            println!("{}", "-".repeat(60));
            for func in &functions {
                println!("{:<30} {}", func.name, func.file);
            }
            println!();
            println!("Total functions: {}", functions.len());
        }
    }

    Ok(())
}

async fn handle_version_command(
    client: &ScriptClient,
    cmd: VersionCommands,
    output: OutputFormat,
) -> Result<()> {
    match cmd {
        VersionCommands::Create {
            script_id,
            description,
        } => {
            let version = client
                .create_version(&script_id, description.as_deref())
                .await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&version)?);
                }
                _ => {
                    println!("Created version: {}", version.version_number);
                    if let Some(desc) = &version.description {
                        println!("  Description: {}", desc);
                    }
                    if let Some(created) = &version.create_time {
                        println!("  Created:     {}", created);
                    }
                    print_success("Version created successfully");
                }
            }
        }
        VersionCommands::List { script_id } => {
            let versions = client.list_versions(&script_id).await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&versions)?);
                }
                _ => {
                    if versions.is_empty() {
                        println!("No versions found");
                        return Ok(());
                    }

                    println!("{:<10} {:<40} CREATED", "VERSION", "DESCRIPTION");
                    println!("{}", "-".repeat(80));
                    for v in &versions {
                        println!(
                            "{:<10} {:<40} {}",
                            v.version_number,
                            v.description.as_deref().unwrap_or("-"),
                            v.create_time.as_deref().unwrap_or("-")
                        );
                    }
                    println!();
                    println!("Total versions: {}", versions.len());
                }
            }
        }
        VersionCommands::Get { script_id, version } => {
            let ver = client.get_version(&script_id, version).await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&ver)?);
                }
                _ => {
                    println!("Version {}:", ver.version_number);
                    if let Some(desc) = &ver.description {
                        println!("  Description: {}", desc);
                    }
                    if let Some(created) = &ver.create_time {
                        println!("  Created:     {}", created);
                    }
                }
            }
        }
    }

    Ok(())
}

async fn handle_deploy_command(
    client: &ScriptClient,
    cmd: DeployCommands,
    output: OutputFormat,
) -> Result<()> {
    match cmd {
        DeployCommands::Create {
            script_id,
            version,
            description,
        } => {
            let deployment = client
                .create_deployment(&script_id, version, description.as_deref())
                .await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&deployment)?);
                }
                _ => {
                    println!("Created deployment:");
                    println!("  Deployment ID: {}", deployment.deployment_id);
                    println!(
                        "  Version:       {}",
                        deployment.version_number.unwrap_or(0)
                    );
                    if let Some(desc) = &deployment.description {
                        println!("  Description:   {}", desc);
                    }
                    for ep in &deployment.entry_points {
                        println!("  Entry Point:   {} ", ep.entry_point_type);
                        if let Some(url) = &ep.web_app_url {
                            println!("    URL: {}", url);
                        }
                    }
                    print_success("Deployment created successfully");
                }
            }
        }
        DeployCommands::List { script_id } => {
            let deployments = client.list_deployments(&script_id).await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&deployments)?);
                }
                _ => {
                    if deployments.is_empty() {
                        println!("No deployments found");
                        return Ok(());
                    }

                    println!(
                        "{:<40} {:<10} {:<30} UPDATED",
                        "DEPLOYMENT ID", "VERSION", "DESCRIPTION"
                    );
                    println!("{}", "-".repeat(100));
                    for d in &deployments {
                        println!(
                            "{:<40} {:<10} {:<30} {}",
                            d.deployment_id,
                            d.version_number
                                .map(|v| v.to_string())
                                .unwrap_or("-".to_string()),
                            d.description.as_deref().unwrap_or("-"),
                            d.update_time.as_deref().unwrap_or("-")
                        );
                    }
                    println!();
                    println!("Total deployments: {}", deployments.len());
                }
            }
        }
        DeployCommands::Get {
            script_id,
            deployment_id,
        } => {
            let deployment = client.get_deployment(&script_id, &deployment_id).await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&deployment)?);
                }
                _ => {
                    println!("Deployment:");
                    println!("  Deployment ID: {}", deployment.deployment_id);
                    println!(
                        "  Version:       {}",
                        deployment.version_number.unwrap_or(0)
                    );
                    if let Some(desc) = &deployment.description {
                        println!("  Description:   {}", desc);
                    }
                    if let Some(updated) = &deployment.update_time {
                        println!("  Updated:       {}", updated);
                    }
                    if !deployment.entry_points.is_empty() {
                        println!("  Entry Points:");
                        for ep in &deployment.entry_points {
                            println!("    - {} ", ep.entry_point_type);
                            if let Some(url) = &ep.web_app_url {
                                println!("      URL: {}", url);
                            }
                        }
                    }
                }
            }
        }
        DeployCommands::Update {
            script_id,
            deployment_id,
            version,
            description,
        } => {
            let deployment = client
                .update_deployment(&script_id, &deployment_id, version, description.as_deref())
                .await?;

            match output {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&deployment)?);
                }
                _ => {
                    println!("Updated deployment:");
                    println!("  Deployment ID: {}", deployment.deployment_id);
                    println!(
                        "  Version:       {}",
                        deployment.version_number.unwrap_or(0)
                    );
                    if let Some(desc) = &deployment.description {
                        println!("  Description:   {}", desc);
                    }
                    print_success("Deployment updated successfully");
                }
            }
        }
        DeployCommands::Delete {
            script_id,
            deployment_id,
        } => {
            client.delete_deployment(&script_id, &deployment_id).await?;

            match output {
                OutputFormat::Json => {
                    println!(
                        r#"{{"status": "deleted", "deployment_id": "{}"}}"#,
                        deployment_id
                    );
                }
                _ => {
                    print_success(&format!("Deleted deployment: {}", deployment_id));
                }
            }
        }
    }

    Ok(())
}

async fn get_metrics(client: &ScriptClient, script_id: &str, output: OutputFormat) -> Result<()> {
    let metrics = client.get_metrics(script_id).await?;

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&metrics)?);
        }
        _ => {
            println!("Script Metrics for {}:", script_id);
            println!();

            println!("Active Users:");
            if metrics.active_users.is_empty() {
                println!("  No data");
            } else {
                for point in &metrics.active_users {
                    println!(
                        "  {} users ({} - {})",
                        point.value,
                        point.start_time.as_deref().unwrap_or("?"),
                        point.end_time.as_deref().unwrap_or("?")
                    );
                }
            }
            println!();

            println!("Total Executions:");
            if metrics.total_executions.is_empty() {
                println!("  No data");
            } else {
                for point in &metrics.total_executions {
                    println!(
                        "  {} executions ({} - {})",
                        point.value,
                        point.start_time.as_deref().unwrap_or("?"),
                        point.end_time.as_deref().unwrap_or("?")
                    );
                }
            }
            println!();

            println!("Failed Executions:");
            if metrics.failed_executions.is_empty() {
                println!("  No data");
            } else {
                for point in &metrics.failed_executions {
                    println!(
                        "  {} failures ({} - {})",
                        point.value,
                        point.start_time.as_deref().unwrap_or("?"),
                        point.end_time.as_deref().unwrap_or("?")
                    );
                }
            }
        }
    }

    Ok(())
}

async fn list_processes(
    client: &ScriptClient,
    script_id: Option<&str>,
    output: OutputFormat,
) -> Result<()> {
    let processes = match script_id {
        Some(id) => client.list_script_processes(id).await?,
        None => client.list_processes().await?,
    };

    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&processes)?);
        }
        _ => {
            if processes.is_empty() {
                println!("No processes found");
                return Ok(());
            }

            println!(
                "{:<15} {:<12} {:<25} {:<25} DURATION",
                "TYPE", "STATUS", "FUNCTION", "START TIME"
            );
            println!("{}", "-".repeat(100));
            for p in &processes {
                println!(
                    "{:<15} {:<12} {:<25} {:<25} {}",
                    p.process_type,
                    p.process_status,
                    p.function_name.as_deref().unwrap_or("-"),
                    p.start_time.as_deref().unwrap_or("-"),
                    p.duration.as_deref().unwrap_or("-")
                );
            }
            println!();
            println!("Total processes: {}", processes.len());
        }
    }

    Ok(())
}
