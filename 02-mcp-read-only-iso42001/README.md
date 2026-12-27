# Lab 02: Read-Only MCP Server with ISO/IEC 42001 Audit Logging

Production-grade template for building a **zero-dependency, 100% Read-Only Model Context Protocol (MCP) server** in Python (`stdio` JSON-RPC 2.0) with bounded FinOps outputs and deterministic JSONL audit trails.

## Security & Governance Controls
- **Read-Only Enforcement:** Allow-listed tools only; zero mutation or secret-retrieval primitives.
- **Token FinOps:** Compact JSON responses with strict truncation bounds to prevent context bloat.
- **ISO/IEC 42001 Traceability:** Every tool invocation is logged with UTC timestamp, tool name, arguments, and status (`mcp_audit.jsonl`).
- **EvalOps Verification:** Automated `test_evalops_mcp.py` validates JSON-RPC handshake, schema integrity, and input sanitization.

## Quick Verification
```bash
python test_evalops_mcp.py
```
