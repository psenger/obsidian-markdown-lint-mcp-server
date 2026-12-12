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

Expect an acknowledgement within a few days, and a fix or mitigation as quickly as the severity warrants.

## Scope notes

Tool calls process supplied content in memory. The client owns vault file access. Schema validation resolves references inside the supplied schema and runs offline. Mermaid rendering uses a native Rust renderer.

The container runs as an unprivileged user. The stdio container supports a read-only filesystem and disabled networking. The HTTP service is intended for local MCP clients and validates Host and Origin headers. See the [read-only stdio example](./docs/howto-mcp-docker.md#run-a-read-only-stdio-container).
