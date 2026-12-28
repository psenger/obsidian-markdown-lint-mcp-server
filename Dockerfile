FROM rust:1.100.1-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d AS build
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

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
COPY --from=build /usr/local/bin/obsidian-markdown-lint-mcp-server /usr/local/bin/
ENV MCP_BIND_ADDRESS=0.0.0.0
USER 65532:65532
ENTRYPOINT ["obsidian-markdown-lint-mcp-server"]
