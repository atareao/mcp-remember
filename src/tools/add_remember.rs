use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::AppState;
use crate::db::operations::{self, AddRememberParams};

#[mcp_tool(
    name = "add_remember",
    description = "Store something to remember. Use when the user says 'remember me that...' or 'remember that...'. This is NOT for tasks or todos — it stores contextual information."
)]
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct AddRemember {
    /// The text to remember
    text: String,
    /// Optional tags for categorization (e.g., ["work", "home"])
    tags: Option<Vec<String>>,
}

impl AddRemember {
    pub async fn call_tool(
        &self,
        state: Arc<Mutex<AppState>>,
    ) -> Result<CallToolResult, CallToolError> {
        let state = state.lock().await;
        let pool = &state.pool;

        let params = AddRememberParams {
            text: self.text.clone(),
            tags: self.tags.clone().unwrap_or_default(),
        };

        let remember = operations::add_remember(pool, params)
            .await
            .map_err(|e| CallToolError::from_message(e.to_string()))?;

        let mut lines = vec![
            format!("✅ Remembered: {}", remember.text),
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
