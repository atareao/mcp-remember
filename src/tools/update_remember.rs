use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations::{self, UpdateRememberParams};

#[mcp_tool(
    name = "update_remember",
    description = "Update the text or tags of an existing remember. Only provided fields are updated."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct UpdateRemember {
    /// The ID of the remember to update
    id: String,
    /// New text for the remember (optional)
    text: Option<String>,
    /// New tags for the remember (optional, replaces existing tags)
    tags: Option<Vec<String>>,
}

impl UpdateRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let params = UpdateRememberParams {
            id: self.id.clone(),
            text: self.text.clone(),
            tags: self.tags.clone(),
        };

        let remember = operations::update_remember(pool, params)
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        let mut lines = vec![
            format!("✏️ Remember updated: {}", remember.text),
            String::new(),
            format!("ID: {}", remember.id),
        ];

        if !remember.tags.is_empty() {
            lines.push(format!("Tags: {}", remember.tags.join(", ")));
        }

        Ok(CallToolResult::text_content(vec![TextContent::from(
            lines.join("\n"),
        )]))
    }
}
