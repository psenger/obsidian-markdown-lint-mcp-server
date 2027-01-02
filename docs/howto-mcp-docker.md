# Run the MCP server in Docker

The Dockerfile builds the Rust executable and packages it in a Debian slim image. Start Docker
with Compose support before following this guide. The build uses the Rust toolchain inside the
builder image.

## Run a shared Streamable HTTP server

Use the shared HTTP service to serve multiple MCP client sessions from one Docker
container. Start it once when you set up the server. Each client connects to the same URL.

### Choose the host port

The default URL is `http://127.0.0.1:3000/mcp`. If port `3000` is already in use, put a
free port in a `.env` file next to `docker-compose.yml`. For example, to use `17373`:

```dotenv
OBSIDIAN_MCP_HTTP_PORT=17373
```

Compose publishes the chosen port on `127.0.0.1`. The server inside the container still
listens on `3000`. Keep the same host port between runs so your MCP configuration stays valid.

### Start the service once

From the repository, build and start the service.

```bash
docker compose up -d --build
docker compose ps obsidian-markdown-lint-mcp-http
docker compose port obsidian-markdown-lint-mcp-http 3000
```

The default Compose startup runs only the HTTP service. Once it is up, Docker's
`unless-stopped` restart policy keeps it available when Docker restarts. If you want it
available after signing in to your Mac, enable **Start Docker Desktop when you sign in**
in Docker Desktop settings. [Docker restart policies](https://docs.docker.com/engine/containers/start-containers-automatically/)

### Register the URL in your MCP client

Use the host address and port printed by `docker compose port` and add `/mcp` to the URL.
These commands use the example port `17373`. Run the command for your client. For Claude Code
local scope, run it from the vault root.

```bash
# Codex
codex mcp add obsidian-markdown-lint --url http://127.0.0.1:17373/mcp

# Claude Code
claude mcp add --transport http --scope local obsidian-markdown-lint \
  http://127.0.0.1:17373/mcp
```

For another MCP client, enter the same Streamable HTTP URL in its MCP settings.

If you have an existing stdio entry with the same name, remove it before registering the URL.
For Codex, use `codex mcp remove obsidian-markdown-lint`. For Claude Code, use
`claude mcp get obsidian-markdown-lint` to check its scope, then remove the entry with
`claude mcp remove` and the matching `--scope`. Start new client sessions to load the HTTP
registration.

### Update or stop the service

Run `docker compose up -d --build` after updating the checkout or changing the host port.
If you change the port, update the URL in each client. To stop the server manually, run:

```bash
docker compose stop obsidian-markdown-lint-mcp-http
```

## Build and register stdio

From the repository, build and check the image.

```bash
docker compose build obsidian-markdown-lint-mcp
docker run --rm obsidian-markdown-lint-mcp --version
```

Register the image with your MCP client. The `-i` flag keeps stdin open for JSON-RPC.
For Claude Code local scope, run the command from the vault root.

```bash
# Codex
codex mcp add obsidian-markdown-lint -- docker run -i --rm obsidian-markdown-lint-mcp

# Claude Code
claude mcp add --transport stdio --scope local obsidian-markdown-lint \
  -- docker run -i --rm obsidian-markdown-lint-mcp
```

For another client, use `docker run -i --rm obsidian-markdown-lint-mcp` as its stdio launch
command. Open a client session in the vault and approve the server if prompted. The client
starts a container for each stdio session, and Docker removes it when the process exits.
The stdio service belongs to the `stdio` Compose profile. Target it by name when building it.

To update the stdio install, rebuild the image and open a new client session. The MCP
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

Use the same flags in your client's Docker launch command to apply them to each session.
Tools receive content from the client and return results over stdin and stdout.

## Troubleshoot a connection

- Start Docker and verify the tagged image exists with `docker image inspect obsidian-markdown-lint-mcp`.
- Confirm the configured transport with `codex mcp get obsidian-markdown-lint`, `claude mcp get obsidian-markdown-lint` from the vault, or your client's MCP settings.
- Use `docker run -i` for stdio. Keep the pipe open through the initialize response. A terminal attached with `-t` can change the JSON-RPC stream.
- Rebuild after code changes and start a new client session.
- If Compose reports a port is already in use, choose another `OBSIDIAN_MCP_HTTP_PORT` and
  rerun startup. Verify the host port with `docker compose port obsidian-markdown-lint-mcp-http 3000`.
- For HTTP, check `docker compose logs obsidian-markdown-lint-mcp-http` and confirm your client
  URLs use the published host port and end in `/mcp`.

See the [README](../README.md) for native installation and the [Docker publishing runbook](releasing-and-docker-publish.md#publishing-the-docker-image) for multi-architecture releases.
