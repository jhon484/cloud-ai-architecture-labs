#!/usr/bin/env python3
"""
Sanitized Reference Template: Read-Only MCP Server (ISO/IEC 42001).
Zero external dependencies (Python stdlib, JSON-RPC 2.0 over stdio).
"""
import datetime
import json
import sys
from pathlib import Path

AUDIT_LOG = Path(__file__).with_name("mcp_audit_sample.jsonl")

TOOLS = [
    {
        "name": "portfolio_health_ro",
        "description": "Read-only summary of architecture standards and compliance posture.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "domain": {"type": "string", "enum": ["aws", "azure", "m365", "all"], "default": "all"}
            },
        },
    }
]


def audit(tool: str, args: dict, ok: bool, detail: str = "") -> None:
    rec = {
        "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "tool": tool,
        "args": args,
        "ok": ok,
        "detail": detail[:160],
    }
    with AUDIT_LOG.open("a", encoding="utf-8") as f:
        f.write(json.dumps(rec, ensure_ascii=False) + "\n")


def handle_portfolio_health(domain: str) -> str:
    baseline = {
        "aws": {"iso": ["27001", "27017", "42001"], "controls": ["OIDC-Keyless", "Checkov", "AWS-Budgets"]},
        "azure": {"iso": ["27001", "27018", "42001"], "controls": ["Entra-MFA", "Defender", "Purview-DLP"]},
        "m365": {"iso": ["27001", "42001"], "controls": ["Zero-Oversharing", "HITL-Teams", "EvalOps-Gate"]},
    }
    data = baseline if domain == "all" else {domain: baseline[domain]}
    return json.dumps({"mode": "read-only", "posture": data}, indent=2)


def respond(msg_id, result=None, error=None) -> None:
    payload = {"jsonrpc": "2.0", "id": msg_id}
    if error is not None:
        payload["error"] = error
    else:
        payload["result"] = result
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()


def main() -> None:
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        msg = json.loads(line)
        method = msg.get("method")
        msg_id = msg.get("id")
        params = msg.get("params") or {}

        if method == "initialize":
            respond(msg_id, {
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "mcp-ro-reference", "version": "1.0.0"},
            })
        elif method == "tools/list":
            respond(msg_id, {"tools": TOOLS})
        elif method == "tools/call":
            name = params.get("name", "")
            args = params.get("arguments") or {}
            try:
                if name != "portfolio_health_ro":
                    raise ValueError(f"Tool not allow-listed: {name}")
                domain = args.get("domain", "all")
                if domain not in ("aws", "azure", "m365", "all"):
                    raise ValueError("Invalid domain")
                text = handle_portfolio_health(domain)
                audit(name, args, True, "ok")
                respond(msg_id, {"content": [{"type": "text", "text": text}]})
            except Exception as e:
                audit(name, args, False, str(e))
                respond(msg_id, {"content": [{"type": "text", "text": f"ERROR: {e}"}], "isError": True})


if __name__ == "__main__":
    main()
