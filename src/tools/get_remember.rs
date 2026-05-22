use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations;

#[mcp_tool(
    name = "get_remember",
    description = "Get a single remember by its ID."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct GetRemember {
    /// The ID of the remember to retrieve
    id: String,
}

impl GetRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let remember = operations::get_remember(pool, self.id.clone())
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        let mut lines = vec![
            format!("📝 Remember: {}", remember.text),
            String::new(),
            format!("ID: {}", remember.id),
            format!("Saved: {}", remember.created_at.format("%Y-%m-%d %H:%M")),
        ];

        if !remember.tags.is_empty() {
            lines.push(format!("Tags: {}", remember.tags.join(", ")));
        }

        Ok(CallToolResult::text_content(vec![TextContent::from(
            lines.join("\n"),
        )]))
    }
}
