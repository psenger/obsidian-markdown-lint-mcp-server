# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

This Obsidian vault contains fixtures for the Rust MCP server in the parent repository. Run
`cargo test --locked --test snapshots` from the repository root to check the inputs and expected outputs.

## Layout and the original → expected contract

- `original/` contains the inputs. Preserve the intentional lint errors, invalid front matter, and Mermaid fences.
- `expected/` contains the expected Markdown. `attachments/expected/test-1/` holds legacy SVGs used to verify exact source extraction.
- `.schemas/` — JSON Schema (draft-07) front-matter contracts, one per note `type`.
- `.markdownlint.json` — the lint ruleset the server enforces.
- `.obsidian/` — Obsidian app config (not relevant to fixture logic).

Compare each input with its matching `expected/` file to review what the tool should produce. Keep the legacy SVGs for the extraction regression test.

Open [Mermaid Gallery](Mermaid%20Gallery.md) in Obsidian for the visual fixtures.
Each folder under `mermaid/` has one note with live Mermaid blocks and embeds for
its expected and generated SVGs. The numbered stress fixtures retain their
saved Pele 1.13.0 reference SVGs. The other expected SVGs came from Pelago.

Run `cargo test --locked --test mermaid_gallery` to refresh the ignored
`generated.svg` files and `generated/` directories through MCP. The comparison
status lists SVG files that differ byte-for-byte from the expected export.
Review each difference in Obsidian. To approve an intentional change, copy the
corresponding generated SVG over its expected SVG and commit that change.

- **test-1** → `render_mermaid_diagrams`: each ` ```mermaid ` fence is replaced by `![label](attachments/test-1/<name>.svg)`, the SVG is written under `attachments/`, and `mermaid_svg_source: base64-embedded` is added to front matter.
- **test-2** → `lint_markdown` auto-fixes: `_em_`→`*em*`, `__strong__`→`**strong**`, bare URL→`<url>`, `*`/`+` list markers→`-`, trailing whitespace stripped, hard tabs→spaces, runs of blank lines collapsed.
- **test-3** → `validate_front_matter` repair: missing `author` added, invalid `category`/`status` mapped to allowed enum values, `tags` padded to the 4-item minimum.

## Front matter schemas (`.schemas/`)

The `type` field selects which schema validates a note (`article`, `brainstorming`, `deep-research`, `how-to`, `meeting`, `strategy`, `technical`). All schemas set `additionalProperties: false` — **unknown keys fail validation**.

Shared rules across every type:

- Required base set: `type, title, author, category, tags, description, summary, status, date_created, date_updated`.
- `category` — must be one of a fixed 30-value enum (e.g. `Software Development`, `Software Architecture`, `DevOps`; `Programming` is **not** valid — see test-3).
- `tags` — 4–12 items, each matching `^[a-z0-9][a-z0-9/_-]*$` (lowercase).
- `status` — `published | draft | in-progress` (`wip` is invalid).
- `version` — semver `x.y.z`; all dates — `YYYY-MM-DD`.

Type-specific required additions: `technical` adds `system, component`; `strategy` adds `version, related, prepared_for, quarter`; `meeting` adds `meeting_date, attendees`; `deep-research` adds `sources`.

These fixture schemas share common definitions. The schemas for installing in a vault live in the repository's [top-level `.schemas/`](../.schemas/) and require `version` on every note type.

## Markdown conventions (`.markdownlint.json`)

Match these when authoring or editing note bodies, since they are the rules the linter normalizes to:

- ATX headings (`#`), dash (`-`) list markers, asterisk emphasis/strong (`*`, `**`).
- 2-space nested-list indent; no trailing-space line breaks; at most 2 consecutive blank lines.
- Fenced code blocks with backticks; `---` for thematic breaks.
- Line-length (MD013) and duplicate-heading (MD024) rules are disabled.
