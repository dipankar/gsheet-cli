//! MCP (Model Context Protocol) server implementation
//!
//! This module provides an MCP server that exposes Google Sheets operations
//! as tools for LLM agents.

pub mod http_transport;
pub mod server;
pub mod tools;
