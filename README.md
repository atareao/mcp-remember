# mcp-rememberme

[![CI](https://github.com/anomalyco/mcp-remember/actions/workflows/ci.yml/badge.svg)](https://github.com/anomalyco/mcp-remember/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A simple MCP server for storing things to remember — **not a todo list**. Use it to store contextual information like "I left the car at home" or "The WiFi password is 1234".

## Quick Start

```bash
cargo run                    # stdio transport, DB at ./rememberme.db
RUST_LOG=debug cargo run     # with debug logging
```

## Configuration

| Env Var | Default | Description |
|---|---|---|
| `REMEMBERME_DB_PATH` | `rememberme.db` | Path to the SQLite database file |
| `MCP_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `MCP_HOST` | `127.0.0.1` | HTTP bind address |
| `MCP_PORT` | `3009` | HTTP port |

### HTTP Transport

```bash
MCP_TRANSPORT=http cargo run
MCP_TRANSPORT=http MCP_PORT=8080 MCP_HOST=0.0.0.0 cargo run
```

## Tools

| Tool | Description | Parameters |
|---|---|---|
| `add_remember` | Store something to remember | `text` (required), `tags` (optional) |
| `list_remembers` | List all remembers (newest first) | `offset` (default 0), `limit` (default 50), `tag` (optional) |
| `search_remembers` | Full-text search | `query` (required), `offset` (default 0), `limit` (default 20), `tag` (optional) |
| `get_remember` | Get a single remember by ID | `id` (required) |
| `update_remember` | Update text or tags | `id` (required), `text` (optional), `tags` (optional) |
| `delete_remember` | Soft delete (can be restored) | `id` (required) |
| `restore_remember` | Restore a soft-deleted remember | `id` (required) |
| `purge_remember` | Permanently delete (cannot undo) | `id` (required) |

### Tags

Organize remembers by context:

```
add_remember(text="WiFi password is 1234", tags=["home", "network"])
list_remembers(tag="home")
```

### Soft Delete

- `delete_remember` hides the remember but keeps it in the database
- `restore_remember` brings it back
- `purge_remember` permanently removes it

## MCP Server Configuration

Add to your MCP client config:

```json
{
  "mcpServers": {
    "rememberme": {
      "command": "cargo",
      "args": ["run", "--manifest-path", "/path/to/mcp-remember/Cargo.toml"]
    }
  }
}
```

Or with a pre-built binary:

```json
{
  "mcpServers": {
    "rememberme": {
      "command": "/path/to/mcp-rememberme"
    }
  }
}
```

## Docker

```bash
# Build and run
docker build -t mcp-rememberme .
docker run -v $(pwd)/data:/data -e REMEMBERME_DB_PATH=/data/rememberme.db mcp-rememberme

# Or with docker-compose
docker compose up -d
```

## Development

```bash
cargo fmt                    # format code
cargo clippy                 # lint
cargo test                   # run tests (22 integration tests)
cargo audit                  # check for vulnerabilities
```

## Differences from mcp-todo

| mcp-rememberme | mcp-todo |
|---|---|
| Stores contextual information | Manages tasks and todos |
| "Remember me that I left the car at home" | "Call the dentist on Friday" |
| No deadlines, priorities, or status | Has due dates, priorities, and completion state |
| Simple: text + tags + timestamps | Complex: projects, tags, recurring, soft-delete |
