# Product Requirements Document: obsidian-markdown-lint-mcp-server

**Codename:** cuddly-coral
**Author:** Philip A Senger
**Status:** Rust port complete on `main` (unreleased post-`0.2.0`)
**Version:** 0.2.0 (`Cargo.toml`)

---

## Problem

Obsidian vault markdown files need consistent quality enforcement: lint rules, typed front matter schemas, and rendered diagrams. Doing this manually is error-prone and tedious.

---

## Solution

A Rust Model Context Protocol (MCP) server that runs as a native executable or in Docker. Tool calls process content as strings. The MCP client reads and writes vault files.

---

## Personas

**Primary user:** Philip A Senger, using MCP clients with Obsidian vault projects. Technical background in both Node.js and Python. Security-conscious about what runs on the host machine.

---

## Scope

### In scope

- Markdown linting with rumdl and Markdownlint rule settings
- Front matter validation against user-supplied JSON Schema Draft 7, with seven bundled examples
- Mermaid diagram rendering to SVG with base64-embedded source in `<metadata>`
- SVG-to-Mermaid extraction for round-trip editing
- A native executable and Docker packaging for stdio and optional Streamable HTTP
- MCP clients that support stdio or Streamable HTTP

### Out of scope

- Volume-mounted vault access
- Batch file processing
- CI/CD integration
- Non-Obsidian markdown flavours (e.g. GitHub wiki, Confluence)
- PDF or PNG output from Mermaid

---

## Architecture

### Transport

The executable defaults to stdio. Docker Compose starts one shared Streamable HTTP server
at `/mcp`. Compose publishes port `3000` on loopback by default and accepts a host-port
override through `OBSIDIAN_MCP_HTTP_PORT`.

### Runtime

**Rust.** Cargo builds one executable with the Rust MCP SDK, rumdl, JSON Schema validation, and Pelago.

### Isolation model

The server is **stateless and content-based**. Tools accept Markdown or SVG strings and return structured results. The client reads vault files, calls tools, and writes outputs back to disk. The container runs without vault volume mounts.

### Docker base image

A multi-stage build compiles the binary in the Rust builder image and runs it as an unprivileged user on Debian slim.

---

## MCP Tools

### `lint_markdown`

```
Input:
  content: string          — markdown to lint
  config?: object          — markdownlint config (contents of .markdownlint.json)

Output:
  errors: Array<{ line, rule, description, detail, context }>
  fixed_content: string    — auto-fixed version of the input
```

- Config is optional; uses the Markdownlint rule set by default if omitted.
- The client reads `{vault}/.markdownlint.json` and passes its contents to the tool.

### `validate_front_matter`

```
Input:
  content: string          — markdown with YAML front matter
  schema: object           — JSON Schema to validate against

Output:
  valid: boolean
  errors: Array<{ path, message }>
```

- Pass the full Draft 7 schema object. Format checks run offline and references can resolve within the supplied schema.
- The client can use the `type` field to choose a schema. The tool validates against the supplied schema object.
- `.schemas/` ships seven starter schemas. Vault owners can customize them and define their own note types.

### `render_mermaid_diagrams`

```
Input:
  content: string          — markdown containing one or more ```mermaid blocks
  attachments_dir: string  — relative vault path, e.g. "attachments"
  document_title: string   — used to create subdirectory slug
  theme?: string           — default | dark | neutral | forest  (default: "default")
  background?: string      — CSS color or "transparent"         (default: "white")

Output:
  modified_content: string   — markdown with code blocks replaced by image links
  svgs: Array<{ filename, path, byte_length, data }>
  errors: Array<{ block_index, source, error }>
```

The tool returns one MCP text block containing JSON. Each `svgs[].data` field is the base64-encoded SVG.
Clients verify the decoded size against `svgs[].byte_length` before writing the attachment.

- Standalone completed Mermaid fences are processed in order.
- Failed blocks are left unchanged in `modified_content`; their error is reported in `errors`.
- Code blocks are replaced with GitHub-style `![description](path/to/file.svg)`.
- SVG path: `{attachments_dir}/{document-title-slug}/{diagram-type}-{n}.svg`
- When at least one diagram renders successfully, the returned front matter includes `mermaid_svg_source: base64-embedded`.
- Each SVG contains the original Mermaid source base64-encoded in `<metadata>`:

```xml
<metadata>
  <mermaid:source xmlns:mermaid="http://mermaid.js.org/" encoding="base64">
    {base64}
  </mermaid:source>
</metadata>
```

Base64 is used rather than raw text or XML CDATA because Mermaid is whitespace-sensitive and XML attribute/text normalization would silently corrupt indentation.

### `extract_mermaid_from_svg`

```
Input:
  svg_content: string      — full SVG file content

Output:
  source: string | null    — original Mermaid diagram source
  mermaid_block: string | null — ready-to-paste ```mermaid block
  error?: string           — present if no embedded source found
```

Enables round-trip editing: render → view in Obsidian → extract → modify → re-render.

---

## Front Matter Schemas

### Discriminator

The example vault conventions use `type` to choose `.schemas/{type}.json`. The client loads that file and passes its contents to `validate_front_matter`. Vaults can add custom note types and define their own fields and constraints.

### Core fields in the bundled schemas

| Field | Type | Constraint |
|---|---|---|
| `type` | string | Matches the note type defined by its schema |
| `title` | string | Non-empty |
| `author` | string | Non-empty |
| `category` | enum | One of 30 defined categories |
| `tags` | string[] | 4–12 items, lowercase-hyphenated |
| `description` | string | One sentence |
| `summary` | string | 2–3 sentences |
| `status` | enum | `published` \| `draft` \| `in-progress` |
| `version` | string | Semver `X.Y.Z` |
| `date_created` | string | `YYYY-MM-DD` |
| `date_updated` | string | `YYYY-MM-DD` |

### Type-specific required fields in the bundled schemas

| Type | Additional required |
|---|---|
| `technical` | `system`, `component` |
| `deep-research` | `sources` (array, min 1) |
| `strategy` | `related`, `prepared_for`, `quarter` |
| `meeting` | `meeting_date`, `attendees` (array, min 1) |

### Schema delivery

Schemas are passed as tool arguments per call (Option A). This keeps the server stateless and allows schema updates without restarting Docker. Schemas reside in the vault at `.schemas/{type}.json`.

---

## Configuration

### Vault configuration files

| File | Purpose |
|---|---|
| `.markdownlint.json` | Linting rules passed to `lint_markdown` |
| `.schemas/{type}.json` | JSON Schema per note type passed to `validate_front_matter` |

### Vault instructions

Keep optional shared vault guidance in `AGENTS.md` inside your Obsidian vault. Claude Code can load that same file directly or import it from `CLAUDE.md` with `@AGENTS.md`. The client decides which tools to call and in what order. See [Vault setup and client instructions](vault-setup.md#client-workflow-instructions-optional).

### MCP registration

The shared Docker service listens at `http://127.0.0.1:3000/mcp` by default. For stdio, set the
client's launch command to the native executable or Docker command. See the
[installation and registration instructions](../README.md#quick-start) and the
[Docker guide](howto-mcp-docker.md).

---

## Non-functional Requirements

| Requirement | Target |
|---|---|
| Baseline container RAM | ≤ 150MB idle |
| Container RAM during render | ≤ 300MB target |
| Startup time | ≤ 5 seconds |
| Mermaid render latency | ≤ 10 seconds per diagram |
| Security | No volume mounts; container runs as an unprivileged user |

---

## Decisions Log

| Decision | Rationale |
|---|---|
| Stdio and Streamable HTTP | Clients can start a process per session or connect to a shared server |
| Rust | Cargo builds and tests the server using one toolchain |
| Content-in/content-out | Avoids volume mounts; preserves container isolation |
| Pelago | Mermaid diagrams render directly to standalone SVG inside the server process |
| Base64 in `<metadata>` over CDATA/attributes | Whitespace-safe; XML attribute normalization corrupts Mermaid source |
| Schemas as tool arguments | Stateless server; schemas can be updated without restart |
| GitHub-style `![](path.svg)` over Obsidian `![[]]` | Portable; renders in GitHub, standard viewers, and Obsidian |
| Content tools with transport-owned sessions | Each tool call depends on its own inputs |

---

## Verification Checklist

Automated coverage for these behaviors lives in `tests/evals.rs`, `tests/snapshots.rs`, `tests/mermaid_gallery.rs`, and `tests/transports.rs`. Manual smoke checks before a release:

- [ ] `docker compose up -d --build obsidian-markdown-lint-mcp-http` starts the shared listener on port 3000
- [ ] `lint_markdown` with deliberate errors returns populated `errors` array and corrected `fixed_content`
- [ ] `validate_front_matter` with a `meeting` file missing `attendees` returns `valid: false`
- [ ] `render_mermaid_diagrams` with a `flowchart LR` block returns base64-encoded SVG, updated Markdown, and `mermaid_svg_source` in front matter
- [ ] Decode base64 from SVG `<metadata>` — matches original Mermaid source exactly
- [ ] `render_mermaid_diagrams` with a broken Mermaid block — original block preserved, error in `errors`
- [ ] `extract_mermaid_from_svg` on a rendered SVG returns the original source as a ` ```mermaid ``` ` block
