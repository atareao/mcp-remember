use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations::{self, ListRemembersParams};

#[mcp_tool(
    name = "list_remembers",
    description = "List all stored remembers, sorted by creation date (newest first). Supports pagination and tag filtering."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct ListRemembers {
    /// Number of results to skip (default: 0)
    offset: Option<i64>,
    /// Maximum number of results (default: 50)
    limit: Option<i64>,
    /// Filter by tag
    tag: Option<String>,
}

impl ListRemembers {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let offset = self.offset.unwrap_or(0);
        let limit = self.limit.unwrap_or(50);

        let result = operations::list_remembers(
            pool,
            ListRemembersParams {
                offset,
                limit,
                tag: self.tag.clone(),
            },
        )
        .await
        .map_err(|e| CallToolError::from_message(e.to_string()))?;

        if result.items.is_empty() {
            let msg = if let Some(ref t) = self.tag {
                format!("No remembers with tag '{}'.", t)
            } else {
                "Nothing remembered.".to_string()
            };
            return Ok(CallToolResult::text_content(vec![TextContent::from(msg)]));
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

        let mut msg = if let Some(ref t) = self.tag {
            format!(
                "📝 Remembers with tag '{}' (showing {} of {}):\n\n{}",
                t,
                result.items.len(),
                result.total,
                lines.join("\n")
            )
        } else {
            format!(
                "📝 Remembers (showing {} of {}):\n\n{}",
                result.items.len(),
                result.total,
                lines.join("\n")
            )
        };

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
