# Vault Setup & Configuration

Configure your Obsidian vault so any MCP client (Codex, Claude Code, Gemini CLI, etc.) can lint notes, validate YAML front matter, and export Mermaid diagrams as editable SVGs using this server.

## Vault layout

Place the optional configuration files you want your client to pass at the root of your Obsidian vault:

```text
vault/
  .markdownlint.json     ← optional rule IDs, aliases, and settings
  .schemas/
    _shared.json         ← shared field definitions (reference only; not loaded at runtime)
    article.json
    how-to.json
    technical.json
    deep-research.json
    strategy.json
    meeting.json
    brainstorming.json
```

Copy any bundled starter schemas you want from [`.schemas/`](../.schemas/) into your vault. Edit them freely or add your own. The [test-vault lint config](../test-obsidian-vault/.markdownlint.json) is a working starting point for `.markdownlint.json`.

## Client workflow instructions (optional)

Because the server is stateless and content-based, your MCP client owns reading and writing vault files. If you want consistent behavior across sessions, save these optional instructions into your **vault's** project-guidance file (for example, `AGENTS.md` for Codex, or imported into `CLAUDE.md` with `@AGENTS.md` for Claude Code):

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

> **Tip:** Reference docs for client project instructions:
> [Codex `AGENTS.md` guide](https://developers.openai.com/codex/guides/agents-md) ·
> [Claude Code memory & imports](https://code.claude.com/docs/en/memory#share-one-file-with-other-coding-tools)

## Front matter schemas

`validate_front_matter` validates offline against whatever JSON Schema Draft 7 object the client passes. The `.schemas/{type}.json` layout is a convention that lets your client pick a schema based on the note's `type` field.

Keep all `$ref` targets self-contained inside the schema object passed to the tool.

### Bundled starter schemas

All seven bundled schemas require these core fields: `type`, `title`, `author`, `category`, `tags`, `description`, `summary`, `status`, `version`, `date_created`, and `date_updated`.

| Bundled note type | Extra required fields |
| --- | --- |
| `article` | core only |
| `how-to` | core only |
| `technical` | `system`, `component` |
| `deep-research` | `sources` (array, min 1) |
| `strategy` | `related`, `prepared_for`, `quarter` |
| `meeting` | `meeting_date`, `attendees` (array, min 1) |
| `brainstorming` | core only |

To add a custom note type (for example, `type: research-log`), create `.schemas/research-log.json` in your vault with your own required fields and constraints, then pass it to `validate_front_matter`.

## Mermaid attachments & round-trip editing

`render_mermaid_diagrams` accepts:

- `theme`: `default` (default), `dark`, `neutral`, or `forest`
- `background`: any CSS color or `transparent` (default: `white`)

When at least one diagram renders successfully, the returned Markdown front matter includes `mermaid_svg_source: base64-embedded`, and each diagram fence is replaced with a portable Markdown image link:

```markdown
![flowchart diagram 1](attachments/system-architecture/flowchart-1.svg)
```

- **Path format:** `{attachments_dir}/{document-title-slug}/{diagram-type}-{n}.svg`
- **Write verification:** base64-decode each `svgs[].data`, verify its byte length matches `svgs[].byte_length`, write the attachment to `svgs[].path`, then save `modified_content`.
- **Source recovery:** each SVG stores the exact original Mermaid source bytes base64-encoded inside `<metadata>`, preserving whitespace and indentation. Pass the SVG text to `extract_mermaid_from_svg` to recover a ready-to-edit ```` ```mermaid ```` block.
- **Partial failure safety:** if Pelago cannot render a block, that fence stays untouched in `modified_content` and the error is reported in `errors`.

## Engine compatibility notes

- **Linting ([rumdl](https://github.com/rvben/rumdl)):** reads rule IDs and aliases from Markdownlint configs. Diagnostic wording, rule options, and auto-fixes can differ slightly from Node `markdownlint` (for example, `rumdl` uses one line-length limit for `MD013`).
- **Mermaid ([Pelago](https://github.com/lazy-mutex/pelago)):** a native Rust port of Obsidian's Pele renderer that outputs standalone SVGs with native SVG text labels by default. See the [Mermaid renderer evaluation](mermaid-renderers.md) for visual comparison notes and latency benchmarks.
