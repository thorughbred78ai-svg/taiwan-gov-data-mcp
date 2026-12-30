#!/usr/bin/env python3
"""MCP protocol integration test for taiwan-gov-data-mcp (stdlib only).

Runs initialize / tools/list / tools/call / resources / prompts against the
built binary. Local-service and central-API calls are reported but only
protocol-shape failures fail the test (services may be offline in CI);
set MCP_TEST_STRICT=1 to also require live data success.

Usage: cargo build --release && python3 tests/mcp_stdio.py [path-to-binary]
Creator: HHHuang, MIT.
"""
import json
import os
import subprocess
import sys

BIN = sys.argv[1] if len(sys.argv) > 1 else "target/release/taiwan-gov-data-mcp"
STRICT = os.environ.get("MCP_TEST_STRICT") == "1"
FAILURES = []


def check(label, cond, detail=""):
    print(("PASS" if cond else "FAIL"), label, detail)
    if not cond:
        FAILURES.append(label)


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
        assert line, f"no response for {method}"
        return json.loads(line)

    init = rpc("initialize", {
        "protocolVersion": "2025-03-26", "capabilities": {},
        "clientInfo": {"name": "mcp_stdio.py", "version": "1.0.0"},
    })
    check("initialize protocol", init["result"]["protocolVersion"] == "2025-03-26")
    check("initialize serverInfo", init["result"]["serverInfo"]["name"] == "taiwan-gov-data-mcp")
    rpc("notifications/initialized", notify=True)
    check("ping", rpc("ping")["result"] == {})

    tools = rpc("tools/list")["result"]["tools"]
    check("tools/list count=37", len(tools) == 37, f"got {len(tools)}")
    writes = [t for t in tools if not t["annotations"]["readOnlyHint"]]
    check("exactly one write tool", len(writes) == 1 and writes[0]["name"] == "gov_service_write")
    check("all tools have object schema",
          all(t["inputSchema"]["type"] == "object" for t in tools))

    def call(name, args=None):
        return rpc("tools/call", {"name": name, "arguments": args or {}})["result"]

    r = call("gov_services_catalog")
    check("catalog ok", r["isError"] is False and len(r["structuredContent"]["data"]["services"]) == 14)

    # Write without confirmation must be refused without sending anything.
    r = call("gov_service_write", {
        "service": "dashboard", "method": "POST",
        "path": "/api/subscriptions", "body": {}, "confirm": False,
    })
    check("write without confirm refused", r["isError"] is True and "NOT SENT" in r["content"][0]["text"])

    # DuckDB read-only SQL: literal+params, temp CSV file, describe, rejects.
    import tempfile
    r = call("duckdb_query", {"sql": "SELECT ?::INTEGER + ?::INTEGER AS total", "params": [40, 2]})
    check("duckdb_query params", r["isError"] is False and r["structuredContent"]["data"]["rows"][0]["total"] == 42)
    with tempfile.TemporaryDirectory() as td:
        csv_path = os.path.join(td, "stations.csv")
        with open(csv_path, "w", encoding="utf-8") as f:
            f.write("county,level\n桃園市,12.5\n新北市,9.0\n桃園市,20.0\n")
        r = call("duckdb_describe_file", {"path": csv_path, "allowed_dir": td})
        check("duckdb_describe_file", r["isError"] is False and r["structuredContent"]["data"]["row_count"] == 3)
        r = call("duckdb_query", {
            "sql": f"SELECT county, count(*) AS n FROM read_csv_auto('{csv_path}') GROUP BY county ORDER BY county",
            "allowed_dir": td,
        })
        check("duckdb_query csv", r["isError"] is False and r["structuredContent"]["data"]["row_count"] == 2)
    for bad_sql in ["DELETE FROM t", "SELECT * FROM read_csv_auto('https://example.com/x.csv')",
                    "ATTACH 'x.db'", "SELECT 1; SELECT 2"]:
        r = call("duckdb_query", {"sql": bad_sql})
        check(f"duckdb rejects {bad_sql[:24]}", r["isError"] is True)

    check("all tools declare collector outputSchema",
          all(t.get("outputSchema", {}).get("properties", {}).get("collector", {})
              .get("properties", {}).get("schema", {}).get("const") == "tw-collector/1"
              for t in tools))
    r = call("gov_services_catalog")
    col = r["structuredContent"].get("collector", {})
    check("catalog collector labels", col.get("schema") == "tw-collector/1"
          and col.get("evidence", {}).get("kind") == "registry"
          and "datum" in col and "unit" in col and "quality" in col, str(col)[:160])
    r = call("water_hub_catalog")
    col = r["structuredContent"].get("collector", {})
    ok = r["isError"] is False
    print(("PASS" if ok else "WARN"), "live water_hub_catalog",
          "" if ok else r["content"][0]["text"][:160])
    if STRICT and not ok:
        FAILURES.append("live water_hub_catalog")
    if ok:
        cat = r["structuredContent"]["data"]["catalog"]
        sat = [c for c in cat if c["category"] == "satellite"]
        check("satellite declared cannot_judge",
              bool(sat) and sat[0]["declared_status"] == "cannot_judge"
              and sat[0]["evidence"]["underlying_kind"] == "satellite")
    r = call("no_such_tool")
    check("unknown tool isError", r["isError"] is True)
    check("failed call collector cannot_judge",
          r["structuredContent"].get("collector", {}).get("quality", {}).get("status") == "cannot_judge")

    live = [
        ("water_level_dashboard", {}),
        ("utility_outages", {"county": "桃園市", "limit": 3}),
        ("hillside_summary", {}),
        ("groundwater_realtime", {"limit": 3}),
        ("ncdr_alerts", {"limit": 3}),
        ("nlsc_town_village_at", {"lon": 121.3, "lat": 25.0}),
        ("data_gov_tw_dataset", {"dataset_id": "6564"}),
        ("wra_iow_river_stations", {"county": "桃園", "limit": 3}),
    ]
    for name, args in live:
        r = call(name, args)
        ok = r["isError"] is False
        print(("PASS" if ok else "WARN"), f"live {name}", "" if ok else r["content"][0]["text"][:160])
        if STRICT and not ok:
            FAILURES.append(f"live {name}")

    res = rpc("resources/list")["result"]["resources"]
    check("resources/list=4", len(res) == 4)
    read = rpc("resources/read", {"uri": "gov://limitations"})["result"]
    check("resources/read limitations", "unknown" in read["contents"][0]["text"])
    prompts = rpc("prompts/list")["result"]["prompts"]
    check("prompts/list=2", len(prompts) == 2)
    got = rpc("prompts/get", {"name": "taiwan_water_situation",
                              "arguments": {"county": "桃園市"}})["result"]
    check("prompts/get", "桃園市" in got["messages"][0]["content"]["text"])

    err = rpc("no/such/method")
    check("unknown method -32601", err["error"]["code"] == -32601)

    proc.stdin.close()
    proc.wait(timeout=10)
    print("FAILURES:", FAILURES or "none")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    raise SystemExit(main())
