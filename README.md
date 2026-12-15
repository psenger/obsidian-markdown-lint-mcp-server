<div align="center">

# obsidian-markdown-lint-mcp-server

**A Rust MCP server for linting, validating, and rendering Markdown in your Obsidian vault.**

[![Rust](https://img.shields.io/badge/Rust-2024-orange)](https://www.rust-lang.org/) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

[Quick start](#quick-start) • [Vault setup](#configuration) • [Upgrading](#upgrading-from-typescript) • [Development](#development)

</div>

---

Use Claude Code to lint Obsidian notes, validate YAML front matter, and convert Mermaid diagrams to editable SVG attachments. Claude Code handles vault file access and passes content to the server. Run the Rust executable directly or use Docker.

## Tools

| Tool | What it does |
|-------|----|
| `lint_markdown` | Runs rumdl with Markdownlint rule settings and returns findings and corrected content |
| `validate_front_matter` | Validates YAML front matter against a JSON Schema you pass in |
| `render_mermaid_diagrams` | Replaces rendered Mermaid fences with Markdown image links and returns SVG attachments |
| `extract_mermaid_from_svg` | Reads a rendered SVG and returns the original Mermaid source as a code block, ready to edit |

## Quick start

```bash
git clone https://github.com/psenger/obsidian-markdown-lint-mcp-server.git
cd obsidian-markdown-lint-mcp-server
```

### Docker with one shared server

```bash
docker compose up -d --build
docker compose port obsidian-markdown-lint-mcp-http 3000
```

Run these commands from the repository with Docker running. Compose starts one Streamable
HTTP server that Codex and Claude Code can share. Docker starts it again when Docker restarts,
unless you stopped the service. The default host port is `3000`. Set
`OBSIDIAN_MCP_HTTP_PORT` in the repository's `.env` if you need a different port.

Use the port printed by Compose to register the same URL in both clients. Run the Claude Code
command from your vault root. [Install Claude Code](https://code.claude.com/docs/en/setup)

```bash
codex mcp add obsidian-markdown-lint --url http://127.0.0.1:3000/mcp
claude mcp add --transport http --scope local obsidian-markdown-lint http://127.0.0.1:3000/mcp
```

The [repository configuration](.mcp.json) tells Claude Code to use the default HTTP URL when
you open this checkout. If you select a custom port, use that port in both registration commands.
See the [Docker guide](docs/howto-mcp-docker.md#run-a-shared-streamable-http-server) for port
selection and replacing an older stdio registration.

### Native executable on macOS or Linux

```bash
cargo install --locked --path . --root "$HOME/.local"
"$HOME/.local/bin/obsidian-markdown-lint-mcp-server" --version
```

Install Rust through rustup before running Cargo. The repository's
[`rust-toolchain.toml`](rust-toolchain.toml) selects the compiler. If your system needs a linker,
use `xcode-select --install` on macOS or install your Linux distribution's C toolchain, such as
`build-essential` on Ubuntu. [Rust installation guide](https://doc.rust-lang.org/book/ch01-01-installation.html)

The install command places the executable at a stable path. Register it from the vault root
to run it over stdio.

```bash
claude mcp add --transport stdio --scope local obsidian-markdown-lint \
  -- "$HOME/.local/bin/obsidian-markdown-lint-mcp-server"
```

Local scope keeps the machine-specific executable path in your Claude Code settings for this vault.

### Check the connection

```bash
claude mcp get obsidian-markdown-lint
```

Run this from the vault root. If a project-scoped entry is pending approval, open Claude Code in
the vault and approve it. Use `/mcp` inside Claude Code to see the connection status and the four
registered tools. Use `--scope user` when registering if you want the server available in every
project. [Claude Code MCP setup and status](https://code.claude.com/docs/en/mcp#server-status)

Ask Claude Code to lint a note you already have, report the findings, and leave the file as it is.
This checks that Claude can read a vault file and call `lint_markdown`.

## Choosing a transport

Stdio gives each client session its own process. Streamable HTTP lets all your Codex and
Claude Code sessions connect to one running server. To run a container per session, follow the
[Docker stdio setup](docs/howto-mcp-docker.md#build-and-register-stdio).

For native HTTP, run the installed binary in a terminal.

```bash
"$HOME/.local/bin/obsidian-markdown-lint-mcp-server" --http
```

Native HTTP reads `PORT` and `MCP_BIND_ADDRESS`, which default to `3000` and `127.0.0.1`.
Register the resulting `http://127.0.0.1:<port>/mcp` URL using the same client commands as the
shared Docker setup.

## Configuration

### Vault layout

Place the configuration files you want Claude Code to use at the vault root:

```
vault/
  .markdownlint.json     ← optional rule IDs, aliases, and settings
  .schemas/
    _shared.json         ← shared field definitions (reference; not loaded at runtime)
    article.json
    how-to.json
    technical.json
    deep-research.json
    strategy.json
    meeting.json
    brainstorming.json
```

Copy the needed files from [`.schemas/`](.schemas/) into `.schemas/` in your vault. Each note schema is self-contained. Keep any local schema customizations when updating. The optional [test-vault lint config](test-obsidian-vault/.markdownlint.json) is a starting point for `.markdownlint.json`.

### CLAUDE.md for your vault

Add these instructions to your vault's `CLAUDE.md` if you want Claude Code to process notes on
request.

````markdown
## Process a vault note

1. Read the requested note. Read .markdownlint.json if present and pass it as
   config to lint_markdown. Use fixed_content as the input for the next step.
2. Read the front matter's type field and pass the corresponding
   .schemas/{type}.json object to validate_front_matter. Report any schema failures.
3. For a Mermaid render, pass the current Markdown, attachments_dir="attachments",
   and the document title to render_mermaid_diagrams. Pass mermaid_theme as theme
   and mermaid_background as background when those front matter keys are present.
4. Report lint, schema, and render findings. When the user requests file changes,
   parse the complete tool response as JSON and base64-decode each svgs[].data.
   Verify the decoded byte count equals svgs[].byte_length, then write those
   bytes to the vault-relative svgs[].path. Save modified_content after all
   linked attachments have been written. Use fixed_content after linting alone.

To edit a rendered diagram, read the SVG and pass it to extract_mermaid_from_svg.
Replace the image link with its returned mermaid_block, edit it, and render again.
````

The render tool accepts `default`, `dark`, `neutral`, or `forest` for `theme` and a CSS color
or `transparent` for `background`. It defaults to the default theme and a white background.
The server writes `mermaid_svg_source: base64-embedded` into the returned Markdown when at least
one diagram renders successfully.

## Front matter schemas

Seven note types are supported. Each schema lives at `.schemas/{type}.json`.

| Type | Extra required fields |
|---|---|
| `article` | core only |
| `how-to` | core only |
| `technical` | `system`, `component` |
| `deep-research` | `sources` (array, min 1) |
| `strategy` | `related`, `prepared_for`, `quarter` |
| `meeting` | `meeting_date`, `attendees` (array, min 1) |
| `brainstorming` | core only |

Core required fields on every type: `type`, `title`, `author`, `category`, `tags`, `description`, `summary`, `status`, `version`, `date_created`, `date_updated`.

The `type` field is the discriminator. Claude reads it from the front matter to select the right schema file before calling `validate_front_matter`.

## Mermaid attachments

The tool returns one SVG per rendered diagram. A note titled “System Architecture” with
`attachments_dir` set to `attachments` receives a link such as:

```markdown
![flowchart diagram 1](attachments/system-architecture/flowchart-1.svg)
```

The client decodes `svgs[].data`, verifies the decoded size against `svgs[].byte_length`,
and writes the bytes to `svgs[].path`. Flowchart labels use native SVG text by default
so they display in viewers that skip embedded HTML. SVG metadata stores the original
Mermaid bytes so `extract_mermaid_from_svg` can recover the source with its indentation intact.

## Upgrading from TypeScript

- **Docker stdio:** Rebuild with `docker compose build obsidian-markdown-lint-mcp`. Existing
  Docker-based entries use the same image name and arguments.
- **Docker HTTP:** Refresh the shared server with
  `docker compose up -d --build obsidian-markdown-lint-mcp-http`.
- **Native:** Install the Rust executable. Update any MCP entry that launches the old Node
  command to use the new executable path. Start it with `--http` if you use native HTTP.

Start a new Claude Code session after changing the install or MCP configuration. To refresh
an installed Rust binary from a newer checkout at the same package version, run:

```bash
cargo install --locked --path . --root "$HOME/.local" --force
```

## Compatibility

The four MCP tool names, argument fields, and JSON result fields carry over to the Rust server. It can extract source from SVGs generated by earlier versions.

- [rumdl](https://github.com/rvben/rumdl) reads rule IDs and aliases from Markdownlint config. Diagnostic wording, available rule options, and fixes can differ. For example, rumdl uses one line-length limit for MD013.
- [Pelago](https://github.com/lazy-mutex/pelago), a Rust port of Obsidian’s Pele renderer, generates standalone SVG. Diagram styling varies by diagram type. The server keeps a Mermaid block in Markdown and returns a per-block error if Pelago cannot render it.
- See the [Mermaid renderer evaluation](docs/mermaid-renderers.md) for the Obsidian fidelity issues, native alternatives, and Pelago trial results.

## Development

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The Cargo suite includes tool evals, vault snapshots, and tests for both MCP transports.
Snapshots compare Markdown, attachment paths, and embedded Mermaid source. See
[CONTRIBUTING.md](CONTRIBUTING.md#tests) for individual test commands.

Run `cargo test --locked --test mermaid_gallery`, then open `test-obsidian-vault`
in Obsidian and select **Mermaid Gallery**. Each fixture note shows the live
Mermaid block, the approved SVG, and a fresh SVG from the MCP server. CI uploads
the comparison vault as `obsidian-mermaid-gallery`. Extract the archive and
open the extracted folder as a vault. [Gallery index](test-obsidian-vault/Mermaid%20Gallery.md)

- [Docker operations and troubleshooting](docs/howto-mcp-docker.md)
- [Tool inputs, outputs, and schema details](docs/PRD.md#mcp-tools)
- [Contributing and releasing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE) © 2026 Philip Senger
