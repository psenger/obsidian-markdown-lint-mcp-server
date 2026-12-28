FROM rust:1.100.1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85 AS build
ARG TARGETARCH
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
# Cargo needs its crate targets to fetch the locked dependencies.
COPY src/main.rs src/lib.rs ./src/
RUN cargo fetch --locked

COPY src/ ./src/
RUN --network=none \
    --mount=type=cache,id=obsidian-markdown-lint-offline-${TARGETARCH},target=/app/target,sharing=locked \
    cargo build --frozen --release \
 && install -m 0755 target/release/obsidian-markdown-lint-mcp-server /usr/local/bin/

FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
COPY --from=build /usr/local/bin/obsidian-markdown-lint-mcp-server /usr/local/bin/
ENV MCP_BIND_ADDRESS=0.0.0.0
USER 65532:65532
ENTRYPOINT ["obsidian-markdown-lint-mcp-server"]
