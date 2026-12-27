#!/usr/bin/env python3
"""EvalOps automated test suite for the Read-Only MCP reference server."""
import json
import subprocess
import sys
from pathlib import Path

SRV = Path(__file__).with_name("mcp_ro_template.py")
LOG = Path(__file__).with_name("mcp_audit_sample.jsonl")


def main() -> None:
    if LOG.exists():
        LOG.unlink()
    reqs = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "portfolio_health_ro", "arguments": {"domain": "aws"}}},
        {"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "delete_everything", "arguments": {}}},
    ]
    proc = subprocess.run(
        [sys.executable, str(SRV)],
        input="\n".join(json.dumps(r) for r in reqs) + "\n",
        text=True,
        capture_output=True,
        timeout=15,
    )
    assert proc.returncode == 0, proc.stderr
    resps = [json.loads(x) for x in proc.stdout.splitlines() if x.strip()]
    assert resps[0]["result"]["serverInfo"]["name"] == "mcp-ro-reference"
    assert len(resps[1]["result"]["tools"]) == 1
    assert "OIDC-Keyless" in resps[2]["result"]["content"][0]["text"]
    assert resps[3]["result"].get("isError") is True
    assert LOG.exists() and len(LOG.read_text(encoding="utf-8").splitlines()) == 2
    LOG.unlink()
    print("EVALOPS_MCP_TESTS_PASSED=4/4")


if __name__ == "__main__":
    main()
