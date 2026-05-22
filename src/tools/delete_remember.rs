use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations;

#[mcp_tool(
    name = "delete_remember",
    description = "Soft delete a remember by ID. The remember is hidden but can be restored. Use purge_remember to permanently delete."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct DeleteRemember {
    /// The ID of the remember to delete
    id: String,
}

impl DeleteRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let text = operations::soft_delete_remember(pool, self.id.clone())
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        Ok(CallToolResult::text_content(vec![TextContent::from(
            format!(
                "🗑️ Deleted: {}\nID: {}\n(Use restore_remember to undo, or purge_remember to permanently delete)",
                text, self.id
            ),
        )]))
    }
}
