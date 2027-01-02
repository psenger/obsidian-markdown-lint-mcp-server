# Contributing

This guide is the operational contract for both **human contributors** and **AI coding agents** working on `obsidian-markdown-lint-mcp-server`.

- **Project overview & install:** [README.md](README.md)
- **Security vulnerabilities:** [SECURITY.md](SECURITY.md) (never open public security issues)
- **Agent coding context:** [CLAUDE.md](CLAUDE.md) (this repository does not have a repo-root `AGENTS.md`)

**obsidian-markdown-lint-mcp-server** uses **trunk-based development**: `main` is the only long-lived branch, it stays green and releasable, and every change arrives through a short-lived branch and a focused pull request.

## Raising issues and logging bugs

Use the repository templates so triage is fast:

- **Bug report:** [`.github/ISSUE_TEMPLATE/bug_report.yml`](.github/ISSUE_TEMPLATE/bug_report.yml) — include reproduction steps, expected vs. actual behavior, environment/version, and relevant logs or minimal Markdown/SVG input.
- **Feature request:** [`.github/ISSUE_TEMPLATE/feature_request.yml`](.github/ISSUE_TEMPLATE/feature_request.yml) — include the problem statement, proposed behavior, and clear acceptance criteria.
- **Other links / config:** [`.github/ISSUE_TEMPLATE/config.yml`](.github/ISSUE_TEMPLATE/config.yml)
- **Security issues:** follow [SECURITY.md](SECURITY.md) using GitHub private vulnerability reporting.

## Developer setup

Install Rust through [rustup](https://rustup.rs/). [`rust-toolchain.toml`](rust-toolchain.toml) pins the compiler version and installs `rustfmt` and `clippy`.

```bash
git clone https://github.com/psenger/obsidian-markdown-lint-mcp-server.git
cd obsidian-markdown-lint-mcp-server
cargo build --locked
```

Install Docker for container builds and authenticate `gh` when working with issues, pull requests, or releases.

> **Pure Rust rule:** Keep the server, build, Docker image, and test tooling free of JavaScript, TypeScript, and Node.js.

## Feature and bug workflow

1. **Issue first:** Ensure an issue exists describing the bug or feature and its acceptance criteria.
2. **Branch** from an up-to-date `main`:
   ```bash
   git switch main && git pull
   git switch -c feature/14-mermaid-theme-option   # or fix/<issue>-<slug>
   ```
3. **Implement & test:** Match the surrounding Rust style. Keep tools stateless and content-in/content-out. For bug fixes, add a failing regression test first when practical.
4. **Run the quality gates** (see [Testing and quality gates](#testing-and-quality-gates) below).
5. **Update docs & changelog:** Update [`CHANGELOG.md`](CHANGELOG.md) under `## [Unreleased]` (`### Added` / `### Changed` / `### Fixed` / `### Security`) and any affected docs in `docs/` or `README.md`.
6. **Commit and open a PR** against `main` using [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md), linking the issue with `Closes #N`.

```mermaid
flowchart LR
  Issue["Issue (bug / feature)"] --> Branch["Branch from main<br/>feature/ or fix/"]
  Branch --> Impl["Implement<br/>(bug: failing test first)"]
  Impl --> Gates["Local gates<br/>fmt, clippy, test, audit"]
  Gates --> PR["Open PR (Closes #N)<br/>+ CHANGELOG.md"]
  PR --> CI["CI green +<br/>maintainer approval"]
  CI --> Merge["Squash-merge to main<br/>(auto-delete branch)"]
```

*(This repository does not currently define `.github/CODEOWNERS`; maintainer review is the approval gate.)*

## Branching, commits, and pull requests

| Item | Format | Example |
| --- | --- | --- |
| Branch | `feature/<issue>-<slug>` or `fix/<issue>-<slug>` | `feature/14-mermaid-theme-option` |
| Commit | `type(scope): subject` ([Conventional Commits](https://www.conventionalcommits.org/)) | `feat(mermaid): add per-document theme override` |

- **Types:** `feat`, `fix`, `chore`, `docs`, `refactor`, `test`
- **Scopes:** code areas (`tools`, `lint`, `validate`, `mermaid`, `server`, `lib`, `schemas`) or repo areas (`ci`, `docker`, `deps`, `readme`, `docs`, `release`)
- Link the issue with `Closes #N`. Do not add `Co-Authored-By` trailers.
- Keep branches short-lived (hours to days) and PRs small and focused. No `develop` or `release/*` branches.

## Review flow and GitHub branch protection

The active `default-branch-protection` ruleset on `main` enforces:

- **No direct pushes**, **no force-pushes**, and **no branch deletion**.
- **Pull request required** with **1 approving review**.
- **Stale approvals dismissed** when new commits are pushed.
- **Extra approval required for unattributed changes.**
- **Delete branch on merge** is enabled at the repository level.

Repository settings allow merge, squash, and rebase, and this project standardizes on **squash-merge** so each PR becomes one commit on `main`.

- **External and Dependabot PRs:** wait for green CI, approve, then squash-merge.
- **Maintainer-authored PRs:** GitHub blocks self-approval, so merge with admin bypass after CI passes:
  ```bash
  gh pr merge <n> --squash --admin --delete-branch
  ```

*(Note: CI status checks are not separately hard-required inside the ruleset object itself, but maintainers treat green `audit`, `test`, and `docker` jobs as mandatory before merging.)*

## Agentic SDLC practices

AI coding agents working in this repository should:

1. Read [CLAUDE.md](CLAUDE.md) for architecture, build commands, tool signatures, and snapshot conventions.
2. Check existing repo skills under `.claude/skills/` (`conventions`, `release`, `start`) when relevant.
3. Prefer MCP tools over ad-hoc scripts when working on Obsidian notes or vault fixtures.
4. Confirm requirements and scope on non-trivial changes before editing, keep changes scoped to the issue, and run the full quality gates before reporting completion.
5. Do not bypass branch protections, push directly to `main`, or alter CI/security pins without explicit maintainer review.

## Specs, artifacts, and documentation

- **Layout and naming:** Keep root docs concise (`README.md`, `CONTRIBUTING.md`, `CLAUDE.md`, `SECURITY.md`, `CHANGELOG.md`). Put detailed guides, specs, runbooks, and evaluations in [`docs/`](docs/) using lowercase `kebab-case.md` (for example, `docs/product.md`, `docs/vault-setup.md`, `docs/releasing-and-docker-publish.md`).
- **Lifecycle states:** Track proposals and plans as GitHub issues before implementation (`draft → approved → implemented → archived`). Update `docs/product.md` when product scope or tool contracts change, and archive or remove obsolete docs rather than leaving conflicting versions around.
- **Visual assets:** Store branding assets in [`docs/assets/`](docs/assets/) as paired `.svg` and `.png` files; keep PNGs under 1 MB (GitHub social preview must be `1280×640`).
- **Committed vs. gitignored artifacts:**
  - *Committed:* `docs/`, `docs/assets/`, `.schemas/*.json`, `.mcp.json`, `test-obsidian-vault/original/`, `test-obsidian-vault/expected/`, `test-obsidian-vault/attachments/expected/`, and shared `.obsidian/` settings (`app.json`, `appearance.json`, `core-plugins.json`).
  - *Gitignored (see [`.gitignore`](.gitignore)):* `/target/`, `coverage/`, `.env`, `.env.*`, `.claude/settings.local.json`, `test-obsidian-vault/.obsidian/workspace*.json`, and fresh Mermaid gallery renders (`/test-obsidian-vault/mermaid/**/generated.svg`, `/test-obsidian-vault/mermaid/**/generated/`).

## Testing and quality gates

Run all gates matching [`.github/workflows/ci.yml`](.github/workflows/ci.yml):

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo audit
```

### Test suites

| Command | Covers |
| --- | --- |
| `cargo test --locked` | All test suites |
| `cargo test --locked --test evals` | Tool correctness against fixtures in `tests/evals/fixtures/` |
| `cargo test --locked --test snapshots` | Vault fixtures through the real pipeline (`test-obsidian-vault/`) |
| `cargo test --locked --test mermaid_gallery` | Refresh the Obsidian Mermaid comparison gallery through MCP |
| `cargo test --locked --test transports` | `stdio` subprocess and Streamable HTTP sessions (ephemeral loopback port) |

### Coverage requirement (CI)

CI enforces at least **95% line coverage** and **95% function coverage** using `cargo-llvm-cov` (pinned in [`.github/workflows/ci.yml`](.github/workflows/ci.yml)):

```bash
rustup component add llvm-tools-preview
cargo llvm-cov --locked --fail-under-lines 95 --fail-under-functions 95
```

Add `--html` to generate a local coverage report.

### Definition of Done (DoD)

A PR is ready to merge when:

- [ ] Code/docs changes match the linked issue's acceptance criteria and stay strictly scoped.
- [ ] Behavior changes include unit, eval, snapshot, or transport tests as appropriate.
- [ ] `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `cargo audit` pass (and CI coverage stays ≥ 95%).
- [ ] Relevant docs and `CHANGELOG.md` (`## [Unreleased]`) are updated with no broken links.
- [ ] Dependency, CI action SHA, or Docker digest updates follow the [supply-chain policy](SECURITY.md#supply-chain).

## Releasing and Docker publishing

Releases are semver tags cut from `main` (`Cargo.toml` `version` is the source of truth), accompanied by a multi-arch (`linux/amd64` + `linux/arm64`) Docker image pushed to `ghcr.io/psenger/obsidian-markdown-lint-mcp`.

For the step-by-step release checklist, multi-arch buildx publishing commands, and Mermaid benchmark instructions, see **[docs/releasing-and-docker-publish.md](docs/releasing-and-docker-publish.md)**.

## Issues, security, and license

- Open issues using the [bug report](.github/ISSUE_TEMPLATE/bug_report.yml) or [feature request](.github/ISSUE_TEMPLATE/feature_request.yml) template.
- For security vulnerabilities, do **not** open a public issue; follow [SECURITY.md](SECURITY.md).
- By contributing, you agree your contributions are licensed under the [MIT License](LICENSE).
