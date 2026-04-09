# dependency-track-cli

CLI tool for OWASP Dependency-Track REST API, written in Rust.

## Skills

- [Testing](.claude/skills/testing.md) — How to run a local Dependency-Track instance for integration testing

## Rules

- Run `cargo clippy -- -D warnings` before committing to ensure code quality.
- Run `cargo fmt --check` to verify formatting.
- All tests must pass (`cargo test`) before committing.
- Use `rustls-tls` (not OpenSSL) for TLS in reqwest.
- Pin GitHub Actions by commit hash, not by tag.

## Environment

- Dependency-Track の PoC 環境は Kubernetes namespace `sss` で運用しています (`kubectl -n sss`)。
