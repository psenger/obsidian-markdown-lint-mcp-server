FROM rust:1.100.1-bookworm AS build
ARG TARGETARCH
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=obsidian-markdown-lint-${TARGETARCH},target=/app/target,sharing=locked \
    cargo build --locked --release \
 && install -m 0755 target/release/obsidian-markdown-lint-mcp-server /usr/local/bin/

FROM debian:bookworm-slim
COPY --from=build /usr/local/bin/obsidian-markdown-lint-mcp-server /usr/local/bin/
ENV MCP_BIND_ADDRESS=0.0.0.0
USER 65532:65532
ENTRYPOINT ["obsidian-markdown-lint-mcp-server"]
