# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in this project, please report it responsibly using GitHub's **Private Vulnerability Reporting** feature.

1. Go to the [Security Advisories](https://github.com/hiboma/dependency-track-cli/security/advisories) page.
2. Click **"Report a vulnerability"**.
3. Provide a detailed description of the issue.

**Please do NOT open a public issue for security vulnerabilities.**

## Response Timeline

- **Acknowledgment**: within 7 days
- **Status update**: within 30 days

## Security Measures

This project employs the following security practices:

- **Dependency management**: Dependabot monitors Cargo and GitHub Actions dependencies weekly.
- **Supply chain security**: GitHub Actions are pinned by commit hash, and OpenSSF Scorecard runs weekly.
- **Code quality**: CI enforces `cargo fmt`, `cargo clippy`, and `cargo test` on every push and pull request.
- **TLS**: Uses `rustls` instead of OpenSSL for memory-safe TLS.
- **Release integrity**: SHA256 checksums are published alongside release binaries.
