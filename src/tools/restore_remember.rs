use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations;

#[mcp_tool(
    name = "restore_remember",
    description = "Restore a soft-deleted remember by ID."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct RestoreRemember {
    /// The ID of the remember to restore
    id: String,
}

impl RestoreRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let remember = operations::restore_remember(pool, self.id.clone())
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        Ok(CallToolResult::text_content(vec![TextContent::from(
            format!("♻️ Restored: {}\nID: {}", remember.text, remember.id),
        )]))
    }
}
