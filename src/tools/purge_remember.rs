use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations;

#[mcp_tool(
    name = "purge_remember",
    description = "Permanently delete a remember by ID. This cannot be undone. Use delete_remember for soft delete instead."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct PurgeRemember {
    /// The ID of the remember to permanently delete
    id: String,
}

impl PurgeRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let text = operations::purge_remember(pool, self.id.clone())
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        Ok(CallToolResult::text_content(vec![TextContent::from(
            format!("💥 Permanently deleted: {}\nID: {}", text, self.id),
        )]))
    }
}
