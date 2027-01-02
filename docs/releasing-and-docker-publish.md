# Releasing, Docker Publishing & Benchmarking

Detailed operational runbooks for maintainers of `obsidian-markdown-lint-mcp-server`. For day-to-day contribution workflow, see [CONTRIBUTING.md](../CONTRIBUTING.md).

## Cutting a release

Releases are semver tags cut from `main`. `Cargo.toml` `version` is the source of truth and `CHANGELOG.md` drives the GitHub release notes. The `/release` Claude skill automates steps 1–5 interactively.

Manually, from a clean, up-to-date `main`:

1. **Pick the version** from commits since the last tag:
   - `feat` → minor
   - `fix` / `chore` / `docs` / `refactor` / `test` → patch
   - `BREAKING CHANGE` or `type!:` → major
2. **Bump and roll the changelog:**
   - Update `version` in [`Cargo.toml`](../Cargo.toml), then refresh [`Cargo.lock`](../Cargo.lock):
     ```bash
     cargo check --offline
     ```
   - In [`CHANGELOG.md`](../CHANGELOG.md), rename `## [Unreleased]` to `## [x.y.z] - YYYY-MM-DD`, add a fresh empty `## [Unreleased]`, and update the compare links at the bottom.
3. **Land the release commit** (`chore(release): cut vx.y.z release`). Because `main` is protected by `default-branch-protection`, open a short-lived `chore/release-vx.y.z` PR (or use `--admin` bypass as maintainer).
4. **Tag and push the tag:**
   ```bash
   git tag -a vx.y.z -m "Release vx.y.z" && git push origin vx.y.z
   ```
5. **Create a draft GitHub release** from the changelog section, review, and publish:
   ```bash
   gh release create vx.y.z --draft --title "vx.y.z" --notes "<the [x.y.z] CHANGELOG section>"
   ```
6. **Publish the multi-arch Docker image** for the new tag (below).

## Publishing the Docker image

The release image is published **multi-arch** (`linux/amd64` + `linux/arm64`) so both Apple Silicon and amd64 hosts pull a native image.

The canonical image is `ghcr.io/psenger/obsidian-markdown-lint-mcp` on GitHub Container Registry (Docker Hub `psenger/obsidian-markdown-lint-mcp` is also supported; see the note at the end).

The multi-stage [Dockerfile](../Dockerfile) compiles the Rust binary from source and ships only the release binary on Debian slim as UID/GID `65532:65532`.

> **Important:**
> - Use a `docker-container` buildx builder; the default `docker` driver cannot push multi-platform images.
> - Use `--push` (not `--load`); multi-platform manifests cannot be loaded into the local daemon.

From a clean, up-to-date `main` checked out at the release tag:

1. **Create the builder** (one-time setup):
   ```bash
   docker buildx create --name multiarch --driver docker-container --use --bootstrap
   ```
2. **Authenticate to GHCR** (`gh` token needs `write:packages`):
   ```bash
   gh auth refresh -s write:packages
   gh auth token | docker login ghcr.io -u psenger --password-stdin
   ```
3. **Build and push both platforms** for `vx.y.z` and `latest`:
   ```bash
   docker buildx build \
     --platform linux/amd64,linux/arm64 \
     -t ghcr.io/psenger/obsidian-markdown-lint-mcp:vx.y.z \
     -t ghcr.io/psenger/obsidian-markdown-lint-mcp:latest \
     --push .
   ```
4. **Verify the multi-arch manifest:**
   ```bash
   docker buildx imagetools inspect ghcr.io/psenger/obsidian-markdown-lint-mcp:vx.y.z
   ```
5. **Make the package public** (first push only): on GitHub → Packages → `obsidian-markdown-lint-mcp` → Package settings, set visibility to **Public** and link it to this repository.

**Docker Hub alternative:** log in with `docker login -u psenger` (using an access token), then run the same `docker buildx build` command with `-t psenger/obsidian-markdown-lint-mcp:vx.y.z -t psenger/obsidian-markdown-lint-mcp:latest`.

## Mermaid benchmark

Measure the optimized release binary over MCP stdio using the gallery fixtures:

```bash
cargo test --release --locked --test mermaid_gallery benchmark_mermaid_gallery -- --ignored --nocapture
```

Optional environment overrides:

- `MERMAID_BENCH_BASELINE`: absolute path to a second release binary to compare on the same machine.
- `MERMAID_BENCH_SERVER`: absolute path to an already built release binary (lets the test harness run in the default Cargo profile).

The benchmark reports median and p95 latency in milliseconds for:
- a fresh process through its first Venn render, and
- repeated renders of five notes through a warm server (multi-diagram notes count as one request).

Timings include MCP serialization and response parsing. Record build revisions, machine specs, and transport alongside published results. See the [Mermaid renderer evaluation](mermaid-renderers.md#render-latency) for recorded baselines.
