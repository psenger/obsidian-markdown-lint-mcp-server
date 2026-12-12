# Run the MCP server in Docker

The Dockerfile builds the Rust executable and packages it in a Debian slim image. Start Docker
with Compose support before following this guide. The build uses the Rust toolchain inside the
builder image.

## Build and register stdio

From the repository, build and check the image.

```bash
docker compose build obsidian-markdown-lint-mcp
docker run --rm obsidian-markdown-lint-mcp --version
```

From the vault root, register the image with Claude Code. The `-i` flag keeps stdin open for JSON-RPC.

```bash
claude mcp add --transport stdio --scope project obsidian-markdown-lint \
  -- docker run -i --rm obsidian-markdown-lint-mcp
claude mcp get obsidian-markdown-lint
```

Open Claude Code in the vault and approve the project server if prompted. Claude Code starts a
stdio container for each session, and Docker removes the container when the process exits.

To update the stdio install, rebuild the image and open a new Claude Code session. The MCP
configuration keeps using the same image tag. The Dockerfile also works with
`docker build -t obsidian-markdown-lint-mcp .`.

## Check stdio from a terminal

Start the container with open stdin and paste this JSON-RPC request as one line.

```bash
docker run -i --rm obsidian-markdown-lint-mcp
```

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"smoke-test","version":"1"}}}
```

A JSON result on stdout confirms the handshake. Send the initialized notification before listing tools or calling them.

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

## Run a read-only stdio container

```bash
docker run -i --rm --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges obsidian-markdown-lint-mcp
```

Use the same flags in the Claude Code registration command to apply them to each session.
Tools receive content from the client and return results over stdin and stdout.

## Run a shared Streamable HTTP server

From the repository, build and start the shared service.

```bash
docker compose up -d --build obsidian-markdown-lint-mcp-http
docker compose ps obsidian-markdown-lint-mcp-http
```

From the vault root, register the loopback endpoint in place of the stdio entry.

```bash
claude mcp add --transport http --scope local obsidian-markdown-lint \
  http://127.0.0.1:3000/mcp
claude mcp get obsidian-markdown-lint
```

Run the same `up -d --build` command after updating the checkout to refresh the service.
Stop the service from the repository when you finish.

```bash
docker compose stop obsidian-markdown-lint-mcp-http
```

## Troubleshoot a connection

- Start Docker and verify the tagged image exists with `docker image inspect obsidian-markdown-lint-mcp`.
- Use `claude mcp get obsidian-markdown-lint` from the vault to confirm the selected transport and command.
- Use `docker run -i` for stdio. Keep the pipe open through the initialize response. A terminal attached with `-t` can change the JSON-RPC stream.
- Rebuild after code changes and start a new Claude Code session.
- For HTTP, check `docker compose logs obsidian-markdown-lint-mcp-http` and confirm the client URL ends in `/mcp`.

See the [README](../README.md) for native installation and the [contribution guide](../CONTRIBUTING.md#publishing-the-docker-image) for multi-architecture releases.
