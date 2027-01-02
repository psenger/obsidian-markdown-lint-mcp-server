# Security policy

## Supported versions

This project is pre-1.0; only the latest release on `main` receives security fixes.

| Version | Supported |
|---|---|
| latest (`main`) | yes |
| older tags | no |

## Reporting a vulnerability

Please report vulnerabilities **privately**. Do not open a public issue.

Use GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. That opens a private thread with the maintainers.

For a suspected supply-chain issue, include the affected package version, action commit, or
image digest if known.

Expect an acknowledgement within a few days, and a fix or mitigation as quickly as the severity warrants.

## Supply chain

### Build controls

- [`Cargo.lock`](./Cargo.lock) records resolved crate versions and registry checksums. CI and
  Docker builds use that lockfile. The Rust compiler version is recorded in
  [`rust-toolchain.toml`](./rust-toolchain.toml).
- GitHub Actions are pinned to full commit SHAs. The [CI workflow](./.github/workflows/ci.yml)
  uses a read-only repository token and sets `persist-credentials: false` for checkout.
- CI audits the application lockfile against the RustSec advisory database with a fixed
  version of `cargo-audit` and enforces dependency license, ban, source, and advisory policies
  with a fixed version of `cargo-deny` ([`deny.toml`](./deny.toml)) before running Cargo tests
  or building the Docker image.
- Tagged releases (`v*`) run the [release supply-chain workflow](./.github/workflows/release.yml)
  to generate a CycloneDX SBOM and emit GitHub Artifact Attestations for both build provenance
  and the SBOM.
- The [Dockerfile](./Dockerfile) pins both official base images to multi-platform digests.
  It downloads locked Cargo dependencies before compiling the binary in a build step with
  networking disabled.

### Reviewing updates

Review changes to crate dependencies, the lockfile, CI actions, and base image pins in pull
requests, including updates opened by [Dependabot](./.github/dependabot.yml). Verify the
upstream source for new dependencies and changed pins. Investigate audit failures and
review warnings before shipping a release.

## Scope notes

Tool calls process supplied content in memory. The client owns vault file access. Schema validation resolves references inside the supplied schema and runs offline. Mermaid rendering uses a native Rust renderer.

The container runs as an unprivileged user. The stdio container supports a read-only filesystem and disabled networking. The HTTP service is intended for local MCP clients and validates Host and Origin headers. See the [read-only stdio example](./docs/howto-mcp-docker.md#run-a-read-only-stdio-container).
