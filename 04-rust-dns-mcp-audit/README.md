# Lab 04: Rust Zero-Dependency Parallel DNS Email Auditor & Read-Only MCP Server

Lightweight, single-binary **Rust** CLI and **Read-Only MCP server** (`stdio` JSON-RPC 2.0) that audits `MX`, `SPF`, and `DMARC` posture across domains in parallel with **zero external crates** (minimal supply-chain attack surface, aligned with `ISO/IEC 42001`).

## Why Rust Here?
- **Single static-style binary (`opt-level = "z"`, `lto = true`, `strip = true`):** runs without Python/Node runtimes.
- **Strict input validation:** blocks command injection and malformed hostnames before invoking DNS lookups.
- **Parallel execution:** audits multiple domains concurrently using `std::thread::scope`.

## Build, Test & Run
```bash
# Unit tests
cargo test

# Parallel CLI mode
cargo run --release -- example.com iana.org

# Read-Only MCP stdio mode
cargo run --release -- --mcp
```
