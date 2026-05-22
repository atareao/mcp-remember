FROM rust:1.85-slim AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release && \
    cp target/release/mcp-rememberme /usr/local/bin/mcp-rememberme

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -s /bin/bash app
USER app

ENV REMEMBERME_DB_PATH=/data/rememberme.db
ENV MCP_TRANSPORT=stdio

RUN mkdir -p /data && chown app:app /data

COPY --from=builder /usr/local/bin/mcp-rememberme /usr/local/bin/mcp-rememberme

VOLUME ["/data"]

ENTRYPOINT ["mcp-rememberme"]
