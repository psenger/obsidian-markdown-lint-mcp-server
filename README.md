<div align="center">

<img src="docs/assets/obsidian-markdown-lint-mcp-server-banner.svg" alt="obsidian-markdown-lint-mcp-server — Rust MCP Server for Obsidian" width="100%">

# obsidian-markdown-lint-mcp-server

**A fast Rust MCP server that keeps Obsidian vaults clean, validated, and diagram-ready.**

[![CI](https://github.com/psenger/obsidian-markdown-lint-mcp-server/actions/workflows/ci.yml/badge.svg)](https://github.com/psenger/obsidian-markdown-lint-mcp-server/actions/workflows/ci.yml)
[![Rust 2024](https://img.shields.io/badge/Rust-2024-38BDF8)](https://www.rust-lang.org/)
[![MCP](https://img.shields.io/badge/MCP-stdio%20%26%20HTTP-A855F7)](https://modelcontextprotocol.io/)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](LICENSE)

[Tools](#tools) • [Quick start](#quick-start) • [Transports](#choosing-a-transport) • [Vault setup](#vault-setup) • [Development](#development) • [Docs](#documentation)

</div>

---

Connect any MCP client (Codex, Claude Code, Gemini CLI, or your own) to lint Obsidian notes, validate YAML front matter offline against JSON Schema, and export Mermaid diagrams as editable standalone SVGs.

Your MCP client reads and writes vault files. This stateless Rust server processes only the content it receives—zero vault volume mounts required—and runs natively or in Docker over **stdio** or **Streamable HTTP**.

## Tools

| Tool | What it does |
| --- | --- |
| `lint_markdown` | Runs [rumdl](https://github.com/rvben/rumdl) with Markdownlint rule settings and returns findings plus auto-fixed Markdown |
| `validate_front_matter` | Validates YAML front matter offline against a JSON Schema Draft 7 object you pass in |
| `render_mermaid_diagrams` | Renders Mermaid blocks with [Pelago](https://github.com/lazy-mutex/pelago) to standalone SVGs, replaces fences with image links, and embeds the original source |
| `extract_mermaid_from_svg` | Recovers the exact original Mermaid source from a rendered SVG as a ready-to-edit code block |

## Quick start

```bash
git clone https://github.com/psenger/obsidian-markdown-lint-mcp-server.git
cd obsidian-markdown-lint-mcp-server
```

### Option 1: Shared Docker HTTP server (recommended)

Start one shared Streamable HTTP container that multiple MCP clients can connect to:

```bash
docker compose up -d --build
docker compose port obsidian-markdown-lint-mcp-http 3000
```

Compose binds to `127.0.0.1:3000` by default and restarts automatically unless stopped. Set `OBSIDIAN_MCP_HTTP_PORT` in `.env` if you need a different port.

Register the endpoint in your MCP client (for Claude Code local scope, run from your vault root):

```bash
# Codex
codex mcp add obsidian-markdown-lint --url http://127.0.0.1:3000/mcp

# Claude Code
claude mcp add --transport http --scope local obsidian-markdown-lint http://127.0.0.1:3000/mcp
```

Other MCP clients can connect directly to `http://127.0.0.1:3000/mcp`. See the [Docker guide](docs/howto-mcp-docker.md) for custom ports, read-only stdio containers, and troubleshooting.

### Option 2: Native executable (macOS / Linux)

Install Rust via [rustup](https://rustup.rs/) ([`rust-toolchain.toml`](rust-toolchain.toml) selects the pinned compiler). On macOS, run `xcode-select --install` if you need a linker; on Ubuntu/Debian, install `build-essential`.

```bash
cargo install --locked --path . --root "$HOME/.local"
"$HOME/.local/bin/obsidian-markdown-lint-mcp-server" --version
```

Register the binary as a stdio server:

```bash
# Codex
codex mcp add obsidian-markdown-lint -- "$HOME/.local/bin/obsidian-markdown-lint-mcp-server"

# Claude Code
claude mcp add --transport stdio --scope local obsidian-markdown-lint \
  -- "$HOME/.local/bin/obsidian-markdown-lint-mcp-server"
```

### Verify the connection

```bash
# Codex
codex mcp get obsidian-markdown-lint

# Claude Code
claude mcp get obsidian-markdown-lint
```

Open a new client session in your vault, approve the server if prompted, and ask it to lint an existing note without modifying the file.

## Choosing a transport

| Transport | Best for | Default endpoint / command |
| --- | --- | --- |
| **Streamable HTTP** | Sharing one running server across multiple client sessions | `http://127.0.0.1:3000/mcp` (Docker Compose or `--http`) |
| **stdio** | One isolated server process per client session | Native binary path or `docker run -i --rm obsidian-markdown-lint-mcp` |

To run native Streamable HTTP directly:

```bash
"$HOME/.local/bin/obsidian-markdown-lint-mcp-server" --http
```

Native HTTP respects `MCP_BIND_ADDRESS` (default `127.0.0.1`) and `PORT` (default `3000`). For containerized stdio, see [Build and register stdio](docs/howto-mcp-docker.md#build-and-register-stdio).

## Vault setup

The server is stateless, so optional lint configs and schemas live inside your Obsidian vault:

- `.markdownlint.json` — optional Markdownlint rule configuration (see [starter config](test-obsidian-vault/.markdownlint.json))
- `.schemas/{type}.json` — JSON Schema Draft 7 files per note type (copy and customize any of the 7 starter schemas in [`.schemas/`](.schemas/))

See **[docs/vault-setup.md](docs/vault-setup.md)** for:

- Full vault layout and starter schema table (`article`, `how-to`, `technical`, `deep-research`, `strategy`, `meeting`, `brainstorming`)
- Optional client workflow instructions snippet for your vault
- Mermaid attachment path format, `theme`/`background` options, and round-trip source extraction
- `rumdl` and `Pelago` compatibility notes

## Development

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The test suite covers tool evals, vault snapshots, Obsidian Mermaid gallery rendering, and both MCP transports. To inspect rendered diagrams in Obsidian, run `cargo test --locked --test mermaid_gallery` and open [`test-obsidian-vault/Mermaid Gallery.md`](test-obsidian-vault/Mermaid%20Gallery.md).

See [CONTRIBUTING.md](CONTRIBUTING.md) for branch rules, coverage gates (95% line/function), and PR workflow.

## Documentation

| Guide | Contents |
| --- | --- |
| [Vault setup & configuration](docs/vault-setup.md) | Vault layout, starter schemas, client workflow snippet, Mermaid attachments, engine notes |
| [Docker guide](docs/howto-mcp-docker.md) | Shared HTTP, containerized stdio, read-only flags, and troubleshooting |
| [Product requirements & tool reference](docs/product.md) | Complete MCP tool inputs/outputs, architecture decisions, and constraints |
| [Mermaid renderer evaluation](docs/mermaid-renderers.md) | Why Pelago was selected, Obsidian fidelity comparisons, and latency results |
| [Releasing & Docker publishing](docs/releasing-and-docker-publish.md) | Release checklist, multi-arch GHCR/Docker Hub builds, and Mermaid benchmark |
| [Contributing](CONTRIBUTING.md) | Contributor & AI agent workflow, branch rules, CI gates, and Definition of Done |
| [Security policy](SECURITY.md) | Vulnerability reporting and supply-chain controls |
| [Changelog](CHANGELOG.md) | Release history |

## License

[MIT](LICENSE) © 2026 Philip Senger

---

<div align="center">

**Clean Markdown, validated front matter, and editable Mermaid SVGs — built in Rust for Obsidian.**

[Report Bug](.github/ISSUE_TEMPLATE/bug_report.yml) • [Request Feature](.github/ISSUE_TEMPLATE/feature_request.yml) • [Documentation](docs/vault-setup.md)

</div>
