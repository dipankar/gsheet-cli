//! gsheet-cli: A comprehensive CLI for managing Google Sheets
//!
//! This library provides the core functionality for the gsheet CLI tool,
//! including Google Sheets API integration, DuckDB caching, and MCP server support.

pub mod api;
pub mod auth;
pub mod cache;
pub mod cli;
pub mod config;
pub mod error;
pub mod mcp;

pub use error::{Error, Result};
