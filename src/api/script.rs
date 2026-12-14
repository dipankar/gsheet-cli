//! Google Apps Script project management and execution
//!
//! This module provides full Apps Script API support including:
//! - Project creation and management
//! - Version control
//! - Deployment management
//! - Function execution
//! - Metrics and process monitoring

use super::http::{build_http_client, timed, RetryDelegate};
use crate::auth::AuthManager;
use crate::error::{Error, Result};
use google_script1::api::{
    Content, CreateProjectRequest, Deployment, DeploymentConfig, ExecutionRequest, Project,
    UpdateDeploymentRequest, Version,
};
use google_script1::hyper_rustls::HttpsConnector;
use google_script1::Script;
use hyper_util::client::legacy::connect::HttpConnector;
use serde::{Deserialize, Serialize};

/// Map a 404 to a more specific not-found error; keep other errors as-is.
fn not_found_as(err: Error, specific: impl FnOnce() -> Error) -> Error {
    match err {
        Error::Api { code: 404, .. } => specific(),
        other => other,
    }
}

/// Type alias for the Script hub
pub type ScriptHub = Script<HttpsConnector<HttpConnector>>;

/// Client for Google Apps Script project management and execution
pub struct ScriptClient {
    hub: ScriptHub,
}

impl ScriptClient {
    /// Create a new ScriptClient from an AuthManager
    pub fn new(auth_manager: &AuthManager) -> Result<Self> {
        let client = build_http_client()?;
        let hub = Script::new(client, auth_manager.authenticator().clone());

        Ok(Self { hub })
    }

    // ==================
    // Project Management
    // ==================

    /// Create a new script project
    pub async fn create_project(
        &self,
        title: &str,
        parent_id: Option<&str>,
    ) -> Result<ProjectInfo> {
        let request = CreateProjectRequest {
            title: Some(title.to_string()),
            parent_id: parent_id.map(|s| s.to_string()),
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .create(request)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, project) = dlg.finish(outcome)?;

        Ok(ProjectInfo::from_api(&project))
    }

    /// Get project metadata
    pub async fn get_project(&self, script_id: &str) -> Result<ProjectInfo> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(self.hub.projects().get(script_id).delegate(&mut dlg).doit()).await;
        let (_, project) = dlg.finish(outcome)?;

        Ok(ProjectInfo::from_api(&project))
    }

    /// Get project content (source files)
    pub async fn get_content(
        &self,
        script_id: &str,
        version: Option<i32>,
    ) -> Result<Vec<ScriptFile>> {
        let mut call = self.hub.projects().get_content(script_id);

        if let Some(v) = version {
            call = call.version_number(v);
        }

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(call.delegate(&mut dlg).doit()).await;
        let (_, content) = dlg.finish(outcome)?;

        let files = content
            .files
            .unwrap_or_default()
            .into_iter()
            .map(ScriptFile::from_api)
            .collect();

        Ok(files)
    }

    /// Update project content (push source files)
    pub async fn update_content(&self, script_id: &str, files: Vec<ScriptFile>) -> Result<()> {
        let api_files: Vec<google_script1::api::File> =
            files.into_iter().map(|f| f.to_api()).collect();

        let content = Content {
            script_id: Some(script_id.to_string()),
            files: Some(api_files),
        };

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .update_content(content, script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        dlg.finish(outcome)?;

        Ok(())
    }

    // ==================
    // Version Management
    // ==================

    /// Create a new version (snapshot) of the project
    pub async fn create_version(
        &self,
        script_id: &str,
        description: Option<&str>,
    ) -> Result<VersionInfo> {
        let version = Version {
            description: description.map(|s| s.to_string()),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .versions_create(version, script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, created) = dlg.finish(outcome)?;

        Ok(VersionInfo::from_api(&created))
    }

    /// Get a specific version
    pub async fn get_version(&self, script_id: &str, version_number: i32) -> Result<VersionInfo> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .versions_get(script_id, version_number)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, version) = dlg.finish(outcome).map_err(|e| {
            not_found_as(e, || {
                Error::VersionNotFound(format!("{}:{}", script_id, version_number))
            })
        })?;

        Ok(VersionInfo::from_api(&version))
    }

    /// List all versions
    pub async fn list_versions(&self, script_id: &str) -> Result<Vec<VersionInfo>> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .versions_list(script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;

        let versions = response
            .versions
            .unwrap_or_default()
            .into_iter()
            .map(|v| VersionInfo::from_api(&v))
            .collect();

        Ok(versions)
    }

    // ==================
    // Deployment Management
    // ==================

    /// Create a new deployment
    pub async fn create_deployment(
        &self,
        script_id: &str,
        version_number: i32,
        description: Option<&str>,
    ) -> Result<DeploymentInfo> {
        let config = DeploymentConfig {
            script_id: Some(script_id.to_string()),
            version_number: Some(version_number),
            description: description.map(|s| s.to_string()),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .deployments_create(config, script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, created) = dlg.finish(outcome)?;

        Ok(DeploymentInfo::from_api(&created))
    }

    /// Get a specific deployment
    pub async fn get_deployment(
        &self,
        script_id: &str,
        deployment_id: &str,
    ) -> Result<DeploymentInfo> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .deployments_get(script_id, deployment_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, deployment) = dlg.finish(outcome).map_err(|e| {
            not_found_as(e, || Error::DeploymentNotFound(deployment_id.to_string()))
        })?;

        Ok(DeploymentInfo::from_api(&deployment))
    }

    /// List all deployments
    pub async fn list_deployments(&self, script_id: &str) -> Result<Vec<DeploymentInfo>> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .deployments_list(script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;

        let deployments = response
            .deployments
            .unwrap_or_default()
            .into_iter()
            .map(|d| DeploymentInfo::from_api(&d))
            .collect();

        Ok(deployments)
    }

    /// Update a deployment
    pub async fn update_deployment(
        &self,
        script_id: &str,
        deployment_id: &str,
        version_number: i32,
        description: Option<&str>,
    ) -> Result<DeploymentInfo> {
        let config = DeploymentConfig {
            script_id: Some(script_id.to_string()),
            version_number: Some(version_number),
            description: description.map(|s| s.to_string()),
            ..Default::default()
        };

        let request = UpdateDeploymentRequest {
            deployment_config: Some(config),
        };

        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .deployments_update(request, script_id, deployment_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, updated) = dlg.finish(outcome)?;

        Ok(DeploymentInfo::from_api(&updated))
    }

    /// Delete a deployment
    pub async fn delete_deployment(&self, script_id: &str, deployment_id: &str) -> Result<()> {
        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .deployments_delete(script_id, deployment_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        dlg.finish(outcome)?;

        Ok(())
    }

    // ==================
    // Metrics & Monitoring
    // ==================

    /// Get project metrics
    pub async fn get_metrics(&self, script_id: &str) -> Result<ScriptMetrics> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .projects()
                .get_metrics(script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, metrics) = dlg.finish(outcome)?;

        Ok(ScriptMetrics::from_api(&metrics))
    }

    /// List processes for a script
    pub async fn list_script_processes(&self, script_id: &str) -> Result<Vec<ProcessInfo>> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(
            self.hub
                .processes()
                .list_script_processes()
                .script_id(script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, response) = dlg.finish(outcome)?;

        let processes = response
            .processes
            .unwrap_or_default()
            .into_iter()
            .map(ProcessInfo::from_api)
            .collect();

        Ok(processes)
    }

    /// List all user processes
    pub async fn list_processes(&self) -> Result<Vec<ProcessInfo>> {
        let mut dlg = RetryDelegate::idempotent();
        let outcome = timed(self.hub.processes().list().delegate(&mut dlg).doit()).await;
        let (_, response) = dlg.finish(outcome)?;

        let processes = response
            .processes
            .unwrap_or_default()
            .into_iter()
            .map(ProcessInfo::from_api)
            .collect();

        Ok(processes)
    }

    // ==================
    // Function Execution
    // ==================

    /// Run an Apps Script function
    pub async fn run_function(
        &self,
        script_id: &str,
        function_name: &str,
        parameters: Vec<serde_json::Value>,
        dev_mode: bool,
    ) -> Result<ScriptResult> {
        let request = ExecutionRequest {
            function: Some(function_name.to_string()),
            parameters: if parameters.is_empty() {
                None
            } else {
                Some(parameters)
            },
            dev_mode: Some(dev_mode),
            ..Default::default()
        };

        let mut dlg = RetryDelegate::non_idempotent();
        let outcome = timed(
            self.hub
                .scripts()
                .run(request, script_id)
                .delegate(&mut dlg)
                .doit(),
        )
        .await;
        let (_, operation) = dlg.finish(outcome)?;

        // Check for execution errors
        if let Some(error) = operation.error {
            let message = error.message.unwrap_or_else(|| "Unknown error".to_string());
            return Err(Error::Script(message));
        }

        Ok(ScriptResult {
            result: operation.response,
            done: operation.done.unwrap_or(false),
        })
    }

    /// List available functions in a script project by reading content
    pub async fn list_functions(&self, script_id: &str) -> Result<Vec<FunctionInfo>> {
        let files = self.get_content(script_id, None).await?;

        let mut functions = Vec::new();
        for file in files {
            for func_name in file.functions {
                functions.push(FunctionInfo {
                    name: func_name,
                    file: file.name.clone(),
                });
            }
        }

        Ok(functions)
    }
}

// ==================
// Data Types
// ==================

/// Information about a script project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub script_id: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub create_time: Option<String>,
    pub update_time: Option<String>,
}

impl ProjectInfo {
    fn from_api(project: &Project) -> Self {
        Self {
            script_id: project.script_id.clone().unwrap_or_default(),
            title: project.title.clone().unwrap_or_default(),
            parent_id: project.parent_id.clone(),
            create_time: project.create_time.as_ref().map(|t| t.to_rfc3339()),
            update_time: project.update_time.as_ref().map(|t| t.to_rfc3339()),
        }
    }
}

/// Script file content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptFile {
    pub name: String,
    pub file_type: ScriptFileType,
    pub source: String,
    pub functions: Vec<String>,
}

impl ScriptFile {
    fn from_api(file: google_script1::api::File) -> Self {
        let functions = file
            .function_set
            .and_then(|fs| fs.values)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|f| f.name)
            .collect();

        Self {
            name: file.name.unwrap_or_default(),
            file_type: ScriptFileType::from_api(file.type_.as_deref()),
            source: file.source.unwrap_or_default(),
            functions,
        }
    }

    fn to_api(&self) -> google_script1::api::File {
        google_script1::api::File {
            name: Some(self.name.clone()),
            type_: Some(self.file_type.to_string()),
            source: Some(self.source.clone()),
            ..Default::default()
        }
    }
}

/// Script file type
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ScriptFileType {
    ServerJs,
    Html,
    Json,
}

impl ScriptFileType {
    fn from_api(type_str: Option<&str>) -> Self {
        match type_str {
            Some("SERVER_JS") => ScriptFileType::ServerJs,
            Some("HTML") => ScriptFileType::Html,
            Some("JSON") => ScriptFileType::Json,
            _ => ScriptFileType::ServerJs,
        }
    }
}

impl std::fmt::Display for ScriptFileType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScriptFileType::ServerJs => write!(f, "SERVER_JS"),
            ScriptFileType::Html => write!(f, "HTML"),
            ScriptFileType::Json => write!(f, "JSON"),
        }
    }
}

/// Version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version_number: i32,
    pub description: Option<String>,
    pub create_time: Option<String>,
}

impl VersionInfo {
    fn from_api(version: &Version) -> Self {
        Self {
            version_number: version.version_number.unwrap_or(0),
            description: version.description.clone(),
            create_time: version.create_time.as_ref().map(|t| t.to_rfc3339()),
        }
    }
}

/// Deployment information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentInfo {
    pub deployment_id: String,
    pub version_number: Option<i32>,
    pub description: Option<String>,
    pub update_time: Option<String>,
    pub entry_points: Vec<EntryPointInfo>,
}

impl DeploymentInfo {
    fn from_api(deployment: &Deployment) -> Self {
        let config = deployment.deployment_config.as_ref();

        let entry_points: Vec<EntryPointInfo> = deployment
            .entry_points
            .as_ref()
            .map(|eps| eps.iter().map(EntryPointInfo::from_api).collect())
            .unwrap_or_default();

        Self {
            deployment_id: deployment.deployment_id.clone().unwrap_or_default(),
            version_number: config.and_then(|c| c.version_number),
            description: config.and_then(|c| c.description.clone()),
            update_time: deployment.update_time.map(|t| t.to_rfc3339()),
            entry_points,
        }
    }
}

/// Entry point information for a deployment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryPointInfo {
    pub entry_point_type: String,
    pub web_app_url: Option<String>,
}

impl EntryPointInfo {
    fn from_api(ep: &google_script1::api::EntryPoint) -> Self {
        let web_app_url = ep.web_app.as_ref().and_then(|wa| wa.url.clone());

        Self {
            entry_point_type: ep.entry_point_type.clone().unwrap_or_default(),
            web_app_url,
        }
    }
}

/// Script metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptMetrics {
    pub active_users: Vec<MetricDataPoint>,
    pub total_executions: Vec<MetricDataPoint>,
    pub failed_executions: Vec<MetricDataPoint>,
}

impl ScriptMetrics {
    fn from_api(metrics: &google_script1::api::Metrics) -> Self {
        Self {
            active_users: metrics
                .active_users
                .as_ref()
                .map(|v| v.iter().map(MetricDataPoint::from_api).collect())
                .unwrap_or_default(),
            total_executions: metrics
                .total_executions
                .as_ref()
                .map(|v| v.iter().map(MetricDataPoint::from_api).collect())
                .unwrap_or_default(),
            failed_executions: metrics
                .failed_executions
                .as_ref()
                .map(|v| v.iter().map(MetricDataPoint::from_api).collect())
                .unwrap_or_default(),
        }
    }
}

/// Single metric data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDataPoint {
    pub value: i64,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

impl MetricDataPoint {
    fn from_api(mv: &google_script1::api::MetricsValue) -> Self {
        Self {
            value: mv.value.map(|v| v as i64).unwrap_or(0),
            start_time: mv.start_time.as_ref().map(|t| t.to_rfc3339()),
            end_time: mv.end_time.as_ref().map(|t| t.to_rfc3339()),
        }
    }
}

/// Process information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub process_type: String,
    pub process_status: String,
    pub function_name: Option<String>,
    pub start_time: Option<String>,
    pub duration: Option<String>,
    pub user_access_level: Option<String>,
}

impl ProcessInfo {
    fn from_api(process: google_script1::api::GoogleAppsScriptTypeProcess) -> Self {
        Self {
            process_type: process.process_type.unwrap_or_default(),
            process_status: process.process_status.unwrap_or_default(),
            function_name: process.function_name,
            start_time: process.start_time.as_ref().map(|t| t.to_rfc3339()),
            duration: process.duration.map(|d| format!("{}s", d.num_seconds())),
            user_access_level: process.user_access_level,
        }
    }
}

/// Information about a function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionInfo {
    pub name: String,
    pub file: String,
}

/// Result of a script execution
#[derive(Debug)]
#[allow(dead_code)]
pub struct ScriptResult {
    /// The return value of the function
    pub result: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Whether the execution is complete
    pub done: bool,
}

impl ScriptResult {
    /// Get the result as a string
    pub fn as_string(&self) -> Option<String> {
        self.result.as_ref().and_then(|m| {
            m.get("result").map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            })
        })
    }

    /// Get the result as JSON value
    pub fn as_json(&self) -> Option<serde_json::Value> {
        self.result.as_ref().and_then(|m| m.get("result").cloned())
    }
}
