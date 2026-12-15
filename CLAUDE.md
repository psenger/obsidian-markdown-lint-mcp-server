# obsidian-markdown-lint-mcp-server

## Project overview

The Rust MCP server lints Markdown, validates front matter, and renders Mermaid diagrams to SVG.
Docker Compose starts one shared HTTP server for Codex and Claude Code. The executable also
supports stdio when launched directly. Claude Code owns vault file I/O.

## Build and run

Keep the server, build, Docker image, and test tooling free of JavaScript,
TypeScript, and Node.js.

```bash
cargo build --locked
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
docker compose build
```

## Running evals

When asked to run evals or check tool correctness, run `cargo test --locked --test evals` and report the result. The evals call the Rust tool functions with fixture data and use the native Mermaid renderer.

## Snapshot tests

Run `cargo test --locked --test snapshots`. Each input and expected result lives under `test-obsidian-vault/`.

- **test-1** checks Mermaid rendering, attachment paths, byte-for-byte Markdown, and exact source extraction from new and older SVGs.
- **test-2** checks the lint fixes byte-for-byte and confirms the corrected Markdown lints clean.
- **test-3** checks that validation rejects the original front matter and accepts the corrected front matter.

To regenerate `original/test-1.md` after editing its snapshot, remove the `mermaid_svg_source` line and replace each image link with the Mermaid fence from the corresponding SVG metadata. To regenerate `expected/test-2.md`, lint `original/test-2.md` and save `fixed_content`.

## MCP server configuration

Follow the [README quick start](README.md#quick-start) to start the shared Docker server or
install the native executable. The repository's [`.mcp.json`](.mcp.json) connects Claude Code
to the shared HTTP server at `http://127.0.0.1:3000/mcp`. See the
[Docker guide](docs/howto-mcp-docker.md) for custom ports and stdio setup.

`src/main.rs` selects the transport. `src/server.rs` registers the tools used by both transports.

## Using the MCP tools

Prefer the MCP tools over reading source or running scripts directly.

**Trigger phrases and what to call:**

| User says | MCP tool to call |
|---|---|
| "lint this markdown", "check this file", "fix markdown" | `mcp__obsidian-markdown-lint__lint_markdown` |
| "validate front matter", "check the schema", "is this front matter valid" | `mcp__obsidian-markdown-lint__validate_front_matter` |
| "render mermaid", "convert diagrams to SVG" | `mcp__obsidian-markdown-lint__render_mermaid_diagrams` |
| "extract mermaid from SVG" | `mcp__obsidian-markdown-lint__extract_mermaid_from_svg` |

**Workflow for linting a file:**
1. Read the file with the `Read` tool
2. Pass the content and the vault's optional `.markdownlint.json` rule settings to `mcp__obsidian-markdown-lint__lint_markdown`
3. If there are errors and the user wants fixes, write `fixed_content` back with the `Write` or `Edit` tool

**Workflow for validating front matter:**
1. Read the file with the `Read` tool
2. Identify the `type` field in the front matter to pick the right schema (see Schema files section)
3. Read the schema file from `.schemas/<type>.json`
4. Pass both to `mcp__obsidian-markdown-lint__validate_front_matter`

## Tool signatures (quick reference)

- `lint_markdown(content, config?)` → `{ errors[], fixed_content }`
- `validate_front_matter(content, schema)` → `{ valid, errors[] }`
- `render_mermaid_diagrams(content, attachments_dir, document_title, theme?, background?)` → `{ modified_content, svgs[], errors[] }`
- `extract_mermaid_from_svg(svg_content)` → `{ source, mermaid_block, error? }`

## Schema files

JSON Schema files live in `.schemas/`. Each maps to a `type` field value:
- `.schemas/article.json` — `type: article`
- `.schemas/how-to.json` — `type: how-to`
- `.schemas/technical.json` — `type: technical` (requires `system`, `component`)
- `.schemas/deep-research.json` — `type: deep-research` (requires `sources`)
- `.schemas/strategy.json` — `type: strategy` (requires `related`, `prepared_for`, `quarter`)
- `.schemas/meeting.json` — `type: meeting` (requires `meeting_date`, `attendees`)
- `.schemas/brainstorming.json` — `type: brainstorming`

## Testing conventions

- Tool evals live in `tests/evals.rs` and read `tests/evals/fixtures/`.
- Vault snapshots live in `tests/snapshots.rs`.
- `tests/transports.rs` drives the stdio executable and the HTTP session lifecycle.
- `src/lint.rs` adapts Markdownlint rule settings to rumdl. `src/validate.rs` validates schemas offline. `src/mermaid.rs` calls Pelago and writes the existing SVG metadata format.
