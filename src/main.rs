use mcp_rememberme::AppState;
use mcp_rememberme::db;
use mcp_rememberme::tools;

use async_trait::async_trait;
use rust_mcp_schema::{
    CompleteResult, ListResourceTemplatesResult, ListResourcesResult, ReadResourceRequestParams,
    ReadResourceResult,
};
use rust_mcp_sdk::mcp_server::{
    HyperServerOptions, McpServerOptions, ServerHandler, ServerRuntime, ToMcpServerHandler,
    hyper_server, server_runtime,
};
use rust_mcp_sdk::schema::{
    CallToolRequestParams, CallToolResult, CompleteRequestParams, Implementation, InitializeResult,
    ListToolsResult, PaginatedRequestParams, ProtocolVersion, RpcError, ServerCapabilities,
    ServerCapabilitiesTools, schema_utils::CallToolError,
};
use rust_mcp_sdk::{McpServer, StdioTransport, TransportOptions};
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct RememberServerHandler {
    pub state: Arc<Mutex<AppState>>,
}

#[async_trait]
impl ServerHandler for RememberServerHandler {
    async fn handle_list_tools_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<ListToolsResult, RpcError> {
        Ok(ListToolsResult {
            meta: None,
            next_cursor: None,
            tools: tools::RememberTools::tools(),
        })
    }

    async fn handle_call_tool_request(
        &self,
        params: CallToolRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<CallToolResult, CallToolError> {
        let tool_params = tools::RememberTools::try_from(params).map_err(CallToolError::new)?;

        let state = self.state.clone();

        match tool_params {
            tools::RememberTools::AddRemember(tool) => tool.call_tool(state).await,
            tools::RememberTools::ListRemembers(tool) => tool.call_tool(state).await,
            tools::RememberTools::DeleteRemember(tool) => tool.call_tool(state).await,
            tools::RememberTools::SearchRemembers(tool) => tool.call_tool(state).await,
            tools::RememberTools::GetRemember(tool) => tool.call_tool(state).await,
            tools::RememberTools::UpdateRemember(tool) => tool.call_tool(state).await,
            tools::RememberTools::PurgeRemember(tool) => tool.call_tool(state).await,
            tools::RememberTools::RestoreRemember(tool) => tool.call_tool(state).await,
        }
    }

    async fn handle_list_resources_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<ListResourcesResult, RpcError> {
        Ok(ListResourcesResult {
            meta: None,
            next_cursor: None,
            resources: vec![],
        })
    }

    async fn handle_list_resource_templates_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<ListResourceTemplatesResult, RpcError> {
        Ok(ListResourceTemplatesResult {
            meta: None,
            next_cursor: None,
            resource_templates: vec![],
        })
    }

    async fn handle_read_resource_request(
        &self,
        _params: ReadResourceRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<ReadResourceResult, RpcError> {
        Err(RpcError::method_not_found())
    }

    async fn handle_complete_request(
        &self,
        _params: CompleteRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<CompleteResult, RpcError> {
        Err(RpcError::method_not_found())
    }
}

fn build_server_details() -> InitializeResult {
    InitializeResult {
        server_info: Implementation {
            name: "MCP RememberMe Server".into(),
            version: "0.1.0".into(),
            title: Some("MCP RememberMe Server".into()),
            description: Some("A simple MCP server for storing things to remember — not a todo list. Use 'remember me that...' to store contextual information.".into()),
            icons: vec![],
            website_url: None,
        },
        capabilities: ServerCapabilities {
            tools: Some(ServerCapabilitiesTools { list_changed: None }),
            resources: None,
            completions: None,
            tasks: None,
            ..Default::default()
        },
        meta: None,
        instructions: Some("Use this server to store things to remember. When a memory is no longer needed, delete it (soft delete). Use purge_remember to permanently delete. This is NOT a todo list — use mcp-todo for tasks.".into()),
        protocol_version: ProtocolVersion::V2025_11_25.into(),
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let db_path =
        std::env::var("REMEMBERME_DB_PATH").unwrap_or_else(|_| "rememberme.db".to_string());

    let pool = match db::operations::create_pool(&db_path).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Failed to create database pool: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = db::schema::init_db(&pool).await {
        tracing::error!("Failed to initialize database: {}", e);
        std::process::exit(1);
    }

    let state = Arc::new(Mutex::new(AppState { pool }));

    let transport = std::env::var("MCP_TRANSPORT").unwrap_or_else(|_| "stdio".to_string());

    match transport.as_str() {
        "stdio" => run_stdio(state).await,
        "http" => run_http(state).await,
        _ => {
            eprintln!("Unknown transport: {}. Use 'stdio' or 'http'", transport);
            std::process::exit(1);
        }
    }
}

async fn run_stdio(state: Arc<Mutex<AppState>>) {
    tracing::info!("Starting MCP RememberMe server (stdio transport)");

    let server_details = build_server_details();
    let transport = match StdioTransport::new(TransportOptions::default()) {
        Ok(t) => t,
        Err(e) => {
            tracing::error!("Failed to create transport: {}", e);
            std::process::exit(1);
        }
    };

    let handler = RememberServerHandler {
        state: state.clone(),
    };

    let server: Arc<ServerRuntime> = server_runtime::create_server(McpServerOptions {
        server_details,
        transport,
        handler: handler.to_mcp_server_handler(),
        task_store: None,
        client_task_store: None,
        message_observer: None,
    });

    tokio::select! {
        result = server.start() => {
            if let Err(e) = result {
                tracing::error!("Server error: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Shutting down...");
        }
    }

    let pool = state.lock().await.pool.clone();
    pool.close().await;
    tracing::info!("Database pool closed");
}

async fn run_http(state: Arc<Mutex<AppState>>) {
    let port: u16 = std::env::var("MCP_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3009);

    let host = std::env::var("MCP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

    tracing::info!(
        "Starting MCP RememberMe server (HTTP transport) on {}:{}",
        host,
        port
    );

    let server_details = build_server_details();
    let handler = RememberServerHandler {
        state: state.clone(),
    };

    let server = hyper_server::create_server(
        server_details,
        handler.to_mcp_server_handler(),
        HyperServerOptions {
            host,
            port,
            ..Default::default()
        },
    );

    tokio::select! {
        result = server.start() => {
            if let Err(e) = result {
                tracing::error!("Server error: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Shutting down...");
        }
    }

    let pool = state.lock().await.pool.clone();
    pool.close().await;
    tracing::info!("Database pool closed");
}
