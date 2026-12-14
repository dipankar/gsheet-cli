//! HTTP/SSE transport for MCP server
//!
//! Provides HTTP-based transport for the MCP server, supporting both
//! single request/response and Server-Sent Events (SSE) for streaming.

use crate::config::AppConfig;
use crate::error::Result;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{error, info};

use super::tools::GSheetTools;

/// HTTP MCP server
pub struct HttpMcpServer {
    tools: Arc<GSheetTools>,
    port: u16,
}

impl HttpMcpServer {
    /// Create a new HTTP MCP server
    pub fn new(config: AppConfig, port: u16) -> Result<Self> {
        let tools = Arc::new(GSheetTools::new(config)?);
        Ok(Self { tools, port })
    }

    /// Run the HTTP server
    pub async fn run(self) -> Result<()> {
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        let listener = TcpListener::bind(&addr).await?;

        info!(port = self.port, "MCP HTTP server listening");
        eprintln!(
            "gsheet-cli MCP server ready at http://127.0.0.1:{}",
            self.port
        );

        loop {
            let (stream, remote_addr) = listener.accept().await?;
            let io = TokioIo::new(stream);
            let tools = Arc::clone(&self.tools);

            tokio::task::spawn(async move {
                let service = service_fn(move |req| {
                    let tools = Arc::clone(&tools);
                    async move { handle_request(req, tools).await }
                });

                if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                    error!(?remote_addr, "Error serving connection: {:?}", err);
                }
            });
        }
    }
}

/// Handle an HTTP request
async fn handle_request(
    req: Request<Incoming>,
    tools: Arc<GSheetTools>,
) -> std::result::Result<Response<Full<Bytes>>, Infallible> {
    let response = match (req.method(), req.uri().path()) {
        (&Method::POST, "/" | "/jsonrpc") => handle_jsonrpc_request(req, tools).await,
        (&Method::GET, "/health") => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "application/json")
            .body(Full::new(Bytes::from(r#"{"status":"ok"}"#)))
            .unwrap(),
        (&Method::GET, "/sse") => handle_sse_request(tools).await,
        (&Method::OPTIONS, _) => {
            // CORS preflight
            Response::builder()
                .status(StatusCode::OK)
                .header("Access-Control-Allow-Origin", "*")
                .header("Access-Control-Allow-Methods", "POST, GET, OPTIONS")
                .header("Access-Control-Allow-Headers", "Content-Type")
                .body(Full::new(Bytes::new()))
                .unwrap()
        }
        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Full::new(Bytes::from("Not Found")))
            .unwrap(),
    };

    Ok(response)
}

/// Handle a JSON-RPC request over HTTP
async fn handle_jsonrpc_request(
    req: Request<Incoming>,
    tools: Arc<GSheetTools>,
) -> Response<Full<Bytes>> {
    // Read the request body
    let body_bytes = match req.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(e) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                &format!("Failed to read body: {}", e),
            );
        }
    };

    // Parse as JSON-RPC request
    let json_req: JsonRpcRequest = match serde_json::from_slice(&body_bytes) {
        Ok(r) => r,
        Err(e) => {
            let response = JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: None,
                result: None,
                error: Some(JsonRpcError {
                    code: -32700,
                    message: format!("Parse error: {}", e),
                }),
            };
            return json_response(&response);
        }
    };

    // Notifications get no JSON-RPC response body.
    if super::server::is_notification(&json_req) {
        return Response::builder()
            .status(StatusCode::ACCEPTED)
            .body(Full::new(Bytes::new()))
            .unwrap_or_else(|_| Response::new(Full::new(Bytes::new())));
    }

    // Handle the request using the shared handler
    let response = super::server::handle_rpc_request(&tools, json_req).await;

    json_response(&response)
}

/// Handle SSE connection
async fn handle_sse_request(_tools: Arc<GSheetTools>) -> Response<Full<Bytes>> {
    // For a basic SSE implementation, we return a placeholder
    // A full implementation would use a streaming body
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "text/event-stream")
        .header("Cache-Control", "no-cache")
        .header("Connection", "keep-alive")
        .header("Access-Control-Allow-Origin", "*")
        .body(Full::new(Bytes::from("data: {\"type\":\"connected\"}\n\n")))
        .unwrap()
}

fn json_response<T: serde::Serialize>(data: &T) -> Response<Full<Bytes>> {
    let body = serde_json::to_string(data).unwrap_or_else(|_| "{}".to_string());
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .header("Access-Control-Allow-Origin", "*")
        .body(Full::new(Bytes::from(body)))
        .unwrap()
}

fn error_response(status: StatusCode, message: &str) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(Full::new(Bytes::from(format!(
            r#"{{"error":"{}"}}"#,
            message
        ))))
        .unwrap()
}

// Re-use JSON-RPC types from server module
use super::server::{JsonRpcError, JsonRpcRequest, JsonRpcResponse};
