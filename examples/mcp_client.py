#!/usr/bin/env python3
"""Minimal MCP stdio client example for taiwan-gov-data-mcp (stdlib only).

Usage:
    cargo build --release
    python3 examples/mcp_client.py [path-to-binary] [county]

Spawns the server, runs initialize -> tools/list -> tools/call
(water_level_dashboard + ncdr_alerts), prints a short summary.
Creator: HHHuang, MIT.
"""
import json
import subprocess
import sys

BIN = sys.argv[1] if len(sys.argv) > 1 else "target/release/taiwan-gov-data-mcp"
COUNTY = sys.argv[2] if len(sys.argv) > 2 else "桃園市"


def main() -> int:
    proc = subprocess.Popen(
        [BIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
    )
    seq = 0

    def rpc(method, params=None, notify=False):
        nonlocal seq
        seq += 1
        msg = {"jsonrpc": "2.0", "method": method, "params": params or {}}
        if not notify:
            msg["id"] = seq
        proc.stdin.write(json.dumps(msg, ensure_ascii=False) + "\n")
        proc.stdin.flush()
        if notify:
            return None
        line = proc.stdout.readline()
        if not line:
            raise RuntimeError("server closed stdout")
        return json.loads(line)

    init = rpc("initialize", {
        "protocolVersion": "2025-03-26",
        "capabilities": {},
        "clientInfo": {"name": "mcp_client.py", "version": "1.0.0"},
    })
    print("server:", init["result"]["serverInfo"], "protocol:", init["result"]["protocolVersion"])
    rpc("notifications/initialized", notify=True)

    tools = rpc("tools/list")["result"]["tools"]
    readonly = sum(1 for t in tools if t["annotations"]["readOnlyHint"])
    print(f"tools: {len(tools)} ({readonly} read-only, {len(tools) - readonly} write)")

    for name, args in [
        ("water_level_warnings", {"county": COUNTY, "limit": 5}),
        ("ncdr_alerts", {"q": COUNTY, "limit": 5}),
    ]:
        resp = rpc("tools/call", {"name": name, "arguments": args})
        result = resp["result"]
        text = result["content"][0]["text"]
        print(f"\n== {name} isError={result['isError']} ==")
        print(text[:1200])

    proc.stdin.close()
    proc.wait(timeout=10)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
