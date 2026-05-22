use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations::{self, SearchRemembersParams};

#[mcp_tool(
    name = "search_remembers",
    description = "Search remembers by text content using full-text search. Supports pagination and tag filtering."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct SearchRemembers {
    /// Search query
    query: String,
    /// Number of results to skip (default: 0)
    offset: Option<i64>,
    /// Maximum number of results (default: 20)
    limit: Option<i64>,
    /// Filter by tag
    tag: Option<String>,
}

impl SearchRemembers {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let offset = self.offset.unwrap_or(0);
        let limit = self.limit.unwrap_or(20);

        let result = operations::search_remembers(
            pool,
            SearchRemembersParams {
                query: self.query.clone(),
                offset,
                limit,
                tag: self.tag.clone(),
            },
        )
        .await
        .map_err(|e| CallToolError::from_message(e.to_string()))?;

        if result.items.is_empty() {
            return Ok(CallToolResult::text_content(vec![TextContent::from(
                format!("No remembers found for '{}'.", self.query),
            )]));
        }

        let lines: Vec<String> = result
            .items
            .iter()
            .map(|r| {
                let mut line = format!(
                    "- [{}] {} (saved: {})",
                    r.id,
                    r.text,
                    r.created_at.format("%Y-%m-%d %H:%M")
                );
                if !r.tags.is_empty() {
                    line.push_str(&format!(" [{}]", r.tags.join(", ")));
                }
                line
            })
            .collect();

        let mut msg = format!(
            "🔍 Found {} remembers for '{}' (showing {}):\n\n{}",
            result.total,
            self.query,
            result.items.len(),
            lines.join("\n")
        );

        let has_more = result.offset + (result.items.len() as i64) < result.total;
        if has_more {
            msg.push_str(&format!(
                "\n\nNext: offset={}",
                result.offset + result.items.len() as i64
            ));
        }

        Ok(CallToolResult::text_content(vec![TextContent::from(msg)]))
    }
}
