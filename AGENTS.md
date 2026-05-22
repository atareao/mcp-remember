# mcp-rememberme

## Quick facts

- **Rust 2024 edition**, single binary crate (`src/main.rs`)
- MCP server for storing things to remember — **NOT a todo list**
- SQLite via `sqlx`, file-based. Path from `REMEMBERME_DB_PATH` env var (default: `rememberme.db`)
- Supports **stdio** (default) and **HTTP** transports via `MCP_TRANSPORT` env var

## Commands

```bash
cargo run                    # run (stdio, DB at ./rememberme.db)
REMEMBERME_DB_PATH=/tmp/test.db cargo run   # custom DB path
MCP_TRANSPORT=http cargo run                # HTTP transport on 127.0.0.1:3009
MCP_TRANSPORT=http MCP_PORT=8080 MCP_HOST=0.0.0.0 cargo run  # custom HTTP bind
RUST_LOG=debug cargo run     # enable debug tracing
cargo fmt                    # format
cargo clippy                 # lint
cargo test                   # run tests (22 integration tests)
```

## Architecture

Single binary, single crate with lib + bin split. Modules:

- `src/lib.rs` — exports `AppState`, `db`, `models`, `tools` for integration tests.
- `src/main.rs` — entry point, `RememberServerHandler` dispatches tool calls. Supports stdio and HTTP transports with graceful shutdown.
- `src/db/schema.rs` — DDL run at startup (`init_db`). Creates `remembers` table + `remembers_fts` (FTS5 virtual table) with sync triggers.
- `src/db/operations.rs` — all SQL queries (add, list, delete, search, get, update, purge, restore).
- `src/tools/mod.rs` — `RememberTools` enum mapping tool names to handler structs.
- `src/tools/*.rs` — one file per MCP tool (8 tools total).
- `src/models/mod.rs` — `Remember` struct.

## Database

- **SQLite** via `sqlx`, file-based.
- Table: `remembers` (UUID PK, text, tags JSON, created_at, deleted_at).
- FTS5 virtual table `remembers_fts` with triggers for sync on insert/update/delete.
- Indexes on `deleted_at` and `tags`.

## Tools (8)

| Tool | Description |
|---|---|
| `add_remember` | Store something to remember. Params: `text` (required), `tags` (optional) |
| `list_remembers` | List all remembers, sorted by created_at (newest first). Params: `offset`, `limit`, `tag` |
| `delete_remember` | Soft delete a remember by ID (can be restored) |
| `search_remembers` | Full-text search via FTS5. Params: `query`, `offset`, `limit`, `tag` |
| `get_remember` | Get a single remember by ID |
| `update_remember` | Update text and/or tags. Params: `id`, `text` (optional), `tags` (optional) |
| `purge_remember` | Permanently delete a remember (cannot undo) |
| `restore_remember` | Restore a soft-deleted remember |

## Conventions

- Edition 2024, `rust-mcp-sdk` 0.9 for MCP protocol.
- Tools use `async-trait`, state passed as `Arc<Mutex<AppState>>` with `SqlitePool`.
- Each tool file follows the same pattern: struct with `call_tool(&self, state)` method.
- New tool: add struct to `src/tools/<name>.rs`, add variant to `RememberTools` enum in `tools/mod.rs`, add match arm in `main.rs` handler.

## Differences from mcp-todo

- **No tasks, no deadlines, no priorities, no projects, no recurring.**
- Stores **contextual information** ("I left the car at home", "The WiFi password is 1234").
- Schema: `remembers` table with text, tags (JSON array), created_at, deleted_at.
- Soft delete by default (`delete_remember`), permanent via `purge_remember`.
- Default HTTP port is **3009** (mcp-todo uses 3003).
- Env var is `REMEMBERME_DB_PATH`.
