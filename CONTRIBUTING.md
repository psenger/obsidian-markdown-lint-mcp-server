# Contributing

**obsidian-markdown-lint-mcp-server** uses **trunk-based development**: `main` is the only long-lived branch, it stays green and releasable, and every change lands through a short-lived branch and a small pull request.

If you use Claude Code in this repo, the `/start`, `/conventions`, and `/release` skills automate the flow below. The manual steps are documented here so the process stands on its own.

## Ground rules

- `main` is the trunk and is **protected**: no direct pushes, every change arrives by PR, and CI must pass.
- Branches are short-lived (hours to days) and named `feature/<issue>-<slug>` or `fix/<issue>-<slug>`.
- PRs are **squash-merged**: one PR becomes one commit on `main`. Keep them small and focused.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/).
- No `develop` or `release/*` branches. Releases are semver tags cut from `main`.

## Developer setup

The [quick start](README.md#quick-start) covers installing the server for use in a vault.
To work on the project, install Rust through [rustup](https://rustup.rs/) and build from the repository.

```bash
git clone https://github.com/psenger/obsidian-markdown-lint-mcp-server.git
cd obsidian-markdown-lint-mcp-server
cargo build --locked
```

The toolchain file selects the compiler and installs rustfmt and Clippy. Install Docker for
container work and authenticate `gh` when working with pull requests or releases.

---

## For developers

1. **Branch** from an up-to-date `main`, with the issue number in the name:
   ```bash
   git switch main && git pull
   git switch -c feature/14-mermaid-theme-option   # or fix/<issue>-<slug>
   ```
2. **Make the change.** Match the surrounding Rust style. Tool functions work with the content supplied by their callers. Add or update tests for any behavior change.
3. **Run the gates** (all must pass):
   ```bash
   cargo fmt --all --check
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   cargo audit
   ```
4. **Record the change** in `CHANGELOG.md` under `## [Unreleased]` (`### Added` / `### Changed` / `### Fixed`):
   ```
   - **scope**: what changed and why. ([#14](issue-url))
   ```
5. **Commit and open a PR** against `main`, filling in the template. CI must be green; a maintainer approves and squash-merges.

### Commit and branch format

| | Format | Example |
|---|---|---|
| Commit | `type(scope): subject` | `feat(mermaid): add per-document theme override` |
| Branch | `type/<issue>-<slug>` | `feature/14-mermaid-theme-option`, `fix/23-lint-trailing-newline` |

- **Types:** `feat`, `fix`, `chore`, `docs`, `refactor`, `test`
- **Scopes:** code areas (`tools`, `lint`, `validate`, `mermaid`, `server`, `lib`, `schemas`) or repo areas (`ci`, `docker`, `deps`, `readme`, `release`)
- Link the issue with `Closes #N`. Do not add `Co-Authored-By` trailers.

### Tests

| Command | Covers |
|---|---|
| `cargo test --locked` | all tests |
| `cargo test --locked --test evals` | tool correctness |
| `cargo test --locked --test snapshots` | vault fixtures through the real pipeline |
| `cargo test --locked --test mermaid_gallery` | refresh the Obsidian comparison gallery through MCP |
| `cargo test --locked --test transports` | stdio subprocess and Streamable HTTP sessions |

Use the tool versions pinned in the [CI workflow](.github/workflows/ci.yml). CI requires at least 95% line coverage and 95% function coverage for application code. Install the matching LLVM tools with `rustup component add llvm-tools-preview`, then run `cargo llvm-cov --locked --fail-under-lines 95 --fail-under-functions 95`. Add `--html` for a local report. The HTTP executable test uses an ephemeral loopback port.

See the [supply-chain policy](SECURITY.md#supply-chain) when updating dependencies or build pins.

### Mermaid benchmark

Measure the optimized server over MCP stdio with the gallery fixtures:

```bash
cargo test --release --locked --test mermaid_gallery benchmark_mermaid_gallery -- --ignored --nocapture
```

Set `MERMAID_BENCH_BASELINE` to an absolute path to a second release binary to compare it on the same machine. To time an already built current release binary, set `MERMAID_BENCH_SERVER` to its absolute path. With that override, the test harness can run in the default Cargo profile.

The benchmark reports median and p95 latency in milliseconds. It measures a fresh process through its first Venn render, then repeated renders of five notes through a running server. A note with multiple Mermaid blocks counts as one request. Timings include MCP serialization and response parsing. Record the build revisions, machine, and transport with the results.

---

## For the repo manager

### Reviewing and merging

- A PR needs **one approving review and green CI** before it merges (enforced by the `default-branch-protection` ruleset).
- Merge with **squash** and delete the branch.
- **Your own PRs:** GitHub does not allow self-approval, so merge them with admin bypass:
  ```bash
  gh pr merge <n> --squash --admin --delete-branch
  ```
  External and Dependabot PRs: approve normally, then squash-merge.

### Cutting a release

Releases are semver tags from `main`; `Cargo.toml` `version` is the source of truth and `CHANGELOG.md` drives the notes. The `/release` skill does steps 1 to 5 interactively. Manually, from a clean, up-to-date `main`:

1. **Pick the version** from the commits since the last tag: `feat` → minor, `fix`/`chore`/`docs`/`refactor`/`test` → patch, `BREAKING CHANGE` or `type!:` → major.
2. **Bump and roll the changelog:**
   ```bash
   # Edit the package version in Cargo.toml, then refresh the local package entry in Cargo.lock.
   cargo check --offline
   ```
   In `CHANGELOG.md`, rename `## [Unreleased]` to `## [x.y.z] - YYYY-MM-DD`, add a fresh empty `## [Unreleased]`, and update the compare links.
3. **Land the release commit** (`chore(release): cut vx.y.z release`). Because `main` is protected, route it through a quick `chore/release-vx.y.z` PR, or merge with `--admin`.
4. **Tag and push the tag** (tags are not blocked by the branch ruleset):
   ```bash
   git tag -a vx.y.z -m "Release vx.y.z" && git push origin vx.y.z
   ```
5. **Create the GitHub release** as a **draft** from the changelog section, then review and publish:
   ```bash
   gh release create vx.y.z --draft --title "vx.y.z" --notes "<the [x.y.z] CHANGELOG section>"
   ```
6. **Publish the Docker image** for the new tag (see [Publishing the Docker image](#publishing-the-docker-image) below).

### Publishing the Docker image

The release image is published **multi-arch** (`linux/amd64` + `linux/arm64`) so users on Apple Silicon and on amd64 servers each pull a native image. The canonical image is `ghcr.io/psenger/obsidian-markdown-lint-mcp` on the GitHub Container Registry; GHCR needs no extra account and authenticates with your `gh` token. (Docker Hub, `psenger/obsidian-markdown-lint-mcp`, works too; see the note at the end.)

The multi-stage Dockerfile compiles the binary from the checked-out source and includes only the release binary in the final stage.

- **Use a `docker-container` builder.** The default buildx builder uses the `docker` driver, which cannot push a multi-platform image. Create a `docker-container` builder once.
- **`--push`, not `--load`.** A multi-platform image cannot be loaded into the local daemon (it will not show in `docker images`); it goes straight to the registry.

From a clean, up-to-date `main` checked out at the release tag:

1. **Create the builder** once.
   ```bash
   docker buildx create --name multiarch --driver docker-container --use --bootstrap
   ```
2. **Log in to GHCR.** Your `gh` token needs the `write:packages` scope, and `docker login` is interactive:
   ```bash
   gh auth refresh -s write:packages
   gh auth token | docker login ghcr.io -u psenger --password-stdin
   ```
3. **Build both arches and push** the `vx.y.z` and `latest` tags:
   ```bash
   docker buildx build \
     --platform linux/amd64,linux/arm64 \
     -t ghcr.io/psenger/obsidian-markdown-lint-mcp:vx.y.z \
     -t ghcr.io/psenger/obsidian-markdown-lint-mcp:latest \
     --push .
   ```
4. **Verify the manifest** lists both platforms:
   ```bash
   docker buildx imagetools inspect ghcr.io/psenger/obsidian-markdown-lint-mcp:vx.y.z
   ```
5. **Make the package public** (first push only). GHCR packages start private: on github.com → Packages → `obsidian-markdown-lint-mcp` → Package settings, set visibility to **Public** and link it to the repo so users can pull without authenticating.

**Docker Hub instead:** log in with `docker login -u psenger` (use an access token, not your password), then run the same `docker buildx build` with `-t psenger/obsidian-markdown-lint-mcp:vx.y.z -t psenger/obsidian-markdown-lint-mcp:latest`.

---

## Issues, security, and license

- Open issues with the bug report or feature request template.
- For security problems, do **not** open a public issue; follow [SECURITY.md](./SECURITY.md).
- By contributing, you agree your contributions are licensed under the [MIT License](./LICENSE).
