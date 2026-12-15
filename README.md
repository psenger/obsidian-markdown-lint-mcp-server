<div align="center">

# obsidian-markdown-lint-mcp-server

**A Rust MCP server for linting, validating, and rendering Markdown in your Obsidian vault.**

[![Rust](https://img.shields.io/badge/Rust-2024-orange)](https://www.rust-lang.org/) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

[Quick start](#quick-start) • [Vault setup](#configuration) • [Upgrading](#upgrading-from-typescript) • [Development](#development)

</div>

---

Connect an MCP client to lint Obsidian notes, validate YAML front matter, and export Mermaid diagrams as editable SVGs. The client reads and writes vault files. The Rust server processes the content it receives and runs as a native executable or in Docker.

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
HTTP server that multiple MCP clients can share. Docker starts it again when Docker restarts,
unless you stopped the service. The default host port is `3000`. Set
`OBSIDIAN_MCP_HTTP_PORT` in the repository's `.env` if you need a different port.

Use the port printed by Compose in your client's Streamable HTTP URL. Run the command for
your client. For Claude Code local scope, run it from the vault root.

```bash
# Codex
codex mcp add obsidian-markdown-lint --url http://127.0.0.1:3000/mcp

# Claude Code
claude mcp add --transport http --scope local obsidian-markdown-lint http://127.0.0.1:3000/mcp
```

Other MCP clients can use `http://127.0.0.1:3000/mcp` as their Streamable HTTP endpoint.
For a custom port or an existing stdio registration, see the [Docker guide](docs/howto-mcp-docker.md#run-a-shared-streamable-http-server).
[Codex MCP setup](https://developers.openai.com/codex/mcp) · [Claude Code MCP setup](https://code.claude.com/docs/en/mcp)

### Native executable on macOS or Linux

```bash
cargo install --locked --path . --root "$HOME/.local"
"$HOME/.local/bin/obsidian-markdown-lint-mcp-server" --version
```

Install Rust through rustup before running Cargo. The repository's
[`rust-toolchain.toml`](rust-toolchain.toml) selects the compiler. If your system needs a linker,
use `xcode-select --install` on macOS or install your Linux distribution's C toolchain, such as
`build-essential` on Ubuntu. [Rust installation guide](https://doc.rust-lang.org/book/ch01-01-installation.html)

Register the executable as a stdio server using the command for your client. For Claude Code
local scope, run it from the vault root.

```bash
# Codex
codex mcp add obsidian-markdown-lint -- "$HOME/.local/bin/obsidian-markdown-lint-mcp-server"

# Claude Code
claude mcp add --transport stdio --scope local obsidian-markdown-lint \
  -- "$HOME/.local/bin/obsidian-markdown-lint-mcp-server"
```

For another MCP client, use the same absolute executable path as its stdio launch command.

### Check the connection

```bash
# Codex
codex mcp get obsidian-markdown-lint

# Claude Code
claude mcp get obsidian-markdown-lint
```

Open a new client session in your vault. Approve the server if the client prompts you.
Ask the client to lint an existing note, report the findings, and leave the file as it is.
This checks that the client can read the note and call `lint_markdown`.

## Choosing a transport

Stdio gives each client session its own process. Streamable HTTP lets multiple clients share
one running server. To start a container per session, follow the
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

Place the configuration files you want your client to use at the vault root:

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

Copy any bundled schemas you want from [`.schemas/`](.schemas/) into your vault. You can edit them or add your own. The optional [test-vault lint config](test-obsidian-vault/.markdownlint.json) is a starting point for `.markdownlint.json`.

### Shared vault instructions

Save the following optional instructions as `AGENTS.md` in your vault root. Codex reads it as
project guidance. For other clients, select the file as project guidance or paste its contents
into a session. [Codex project instructions](https://developers.openai.com/codex/guides/agents-md)

````markdown
## Process a vault note

Make sure the Obsidian Markdown Lint MCP server is connected and you can read
the vault. If the tools are unavailable, report the connection problem.

1. Read the requested note and perform the operations the user asked for.
   Write changes only when the user requests them.
2. For linting, call `lint_markdown` with the note as `content`. If the vault
   has `.markdownlint.json`, pass its parsed object as `config`. Report the
   findings and use `fixed_content` for subsequent requested steps or a lint-only save.
3. For validation, read `type` from the current front matter and load
   `.schemas/{type}.json` from the vault. Call `validate_front_matter` with the
   Markdown as `content` and the parsed schema as `schema`. Report a missing
   type, missing schema, or validation errors.
4. For Mermaid export, call `render_mermaid_diagrams` with the current Markdown
   as `content`, `attachments_dir` set to `attachments`, and `document_title`
   set to the note title or filename stem. Pass `mermaid_theme` as `theme` and
   `mermaid_background` as `background` when those front matter keys are present.
   Report tool errors and any failed blocks listed in `errors`.
5. When saving a render, base64-decode each `svgs[].data` and verify its byte
   count against `svgs[].byte_length`. Write it to `svgs[].path` relative to the
   vault root. Save `modified_content` only after all returned attachments are written.

To edit a rendered diagram, read the SVG and pass it as `svg_content` to
`extract_mermaid_from_svg`. Use the returned `mermaid_block` to restore the
Mermaid source in place of the image link, then edit or render again as requested.
````

For Claude Code, add this line to `CLAUDE.md` next to `AGENTS.md` if your session does not load
`AGENTS.md` directly. If `CLAUDE.md` already exists, keep its contents and add the import.
[Claude Code project instructions](https://code.claude.com/docs/en/memory#share-one-file-with-other-coding-tools)

```markdown
@AGENTS.md
```

The render tool accepts `default`, `dark`, `neutral`, or `forest` for `theme` and a CSS color
or `transparent` for `background`. It defaults to the default theme and a white background.
The server writes `mermaid_svg_source: base64-embedded` into the returned Markdown when at least
one diagram renders successfully.

## Front matter schemas

Use the seven bundled schemas as a starting point. Adapt them or create your own JSON Schema Draft 7 files to match the notes in your vault. For example, save `.schemas/research-log.json` for notes with `type: research-log`, then configure your MCP client to pass that schema to `validate_front_matter`.

`validate_front_matter` uses the schema object the client supplies. The `.schemas/{type}.json` layout is a convention your client can use to select the file.

| Bundled note type | Extra required fields |
|---|---|
| `article` | core only |
| `how-to` | core only |
| `technical` | `system`, `component` |
| `deep-research` | `sources` (array, min 1) |
| `strategy` | `related`, `prepared_for`, `quarter` |
| `meeting` | `meeting_date`, `attendees` (array, min 1) |
| `brainstorming` | core only |

All seven bundled schemas require `type`, `title`, `author`, `category`, `tags`, `description`, `summary`, `status`, `version`, `date_created`, and `date_updated`. Your custom schema defines its own required fields and constraints.

Validation runs offline. Keep `$ref` targets inside the schema you pass to the tool.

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

Start a new client session after changing the install or MCP configuration. To refresh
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
