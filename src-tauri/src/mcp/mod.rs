//! Scaffold for the Model Context Protocol (MCP) integration.
//!
//! Komorebi will act as an MCP host — spawning tool-providing servers
//! (filesystem, web, shell, custom) and exposing their capabilities to the
//! local inference loop. Concrete transports (stdio, SSE, WebSocket) plug in
//! behind the `Transport` trait below.
//!
//! This module is intentionally skeletal: it freezes the shape of the
//! integration so feature work can land incrementally without a big
//! architectural churn later.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// A tool advertised by an MCP server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Wire-level transport — JSON-RPC in, JSON-RPC out.
#[async_trait]
pub trait Transport: Send + Sync {
    async fn send(&self, payload: serde_json::Value) -> anyhow::Result<serde_json::Value>;
}

/// Handle to a running MCP server. Concrete transports wrap around this.
pub struct McpClient {
    transport: Box<dyn Transport>,
}

impl McpClient {
    pub fn new(transport: Box<dyn Transport>) -> Self {
        Self { transport }
    }

    /// Placeholder — real impl issues the MCP `tools/list` JSON-RPC call and
    /// parses the response into `Tool`s.
    pub async fn list_tools(&self) -> anyhow::Result<Vec<Tool>> {
        let _ = self
            .transport
            .send(serde_json::json!({ "method": "tools/list" }))
            .await?;
        Ok(vec![])
    }
}
