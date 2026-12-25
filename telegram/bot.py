#!/usr/bin/env python3
"""Telegram bot example consuming taiwan-gov-data-mcp via stdio JSON-RPC.

Commands (whitelisted chats only):
    /water [county]    water-level warnings (default 桃園市)
    /outage [county]   utility outages (default 桃園市)
    /alerts [keyword]  NCDR disaster alerts
    /tools             list MCP tools

Env:
    TELEGRAM_BOT_TOKEN        required, never commit it
    TELEGRAM_ALLOWED_CHAT_IDS comma-separated chat ids (required)
    GOV_MCP_BIN               path to taiwan-gov-data-mcp binary
                              (default ../target/release/taiwan-gov-data-mcp)

Stdlib only. Creator: HHHuang, MIT.
"""
import json
import os
import subprocess
import sys
import urllib.request

BIN = os.environ.get(
    "GOV_MCP_BIN",
    os.path.join(os.path.dirname(__file__), "..", "target", "release", "taiwan-gov-data-mcp"),
)


class McpClient:
    """Minimal MCP stdio client: initialize once, then tools/call."""

    def __init__(self, binary=BIN):
        self.proc = subprocess.Popen(
            [binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        )
        self.seq = 0
        self._rpc("initialize", {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": {"name": "telegram-bot-example", "version": "1.0.0"},
        })
        self._rpc("notifications/initialized", notify=True)

    def _rpc(self, method, params=None, notify=False):
        self.seq += 1
        msg = {"jsonrpc": "2.0", "method": method, "params": params or {}}
        if not notify:
            msg["id"] = self.seq
        self.proc.stdin.write(json.dumps(msg, ensure_ascii=False) + "\n")
        self.proc.stdin.flush()
        if notify:
            return None
        line = self.proc.stdout.readline()
        if not line:
            raise RuntimeError("MCP server closed stdout")
        return json.loads(line)

    def call_tool(self, name, arguments=None):
        resp = self._rpc("tools/call", {"name": name, "arguments": arguments or {}})
        return resp["result"]

    def list_tools(self):
        return self._rpc("tools/list")["result"]["tools"]


def allowed_chat_ids():
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {int(x) for x in raw.split(",") if x.strip().lstrip("-").isdigit()}


def parse_command(text):
    parts = (text or "").strip().split(maxsplit=1)
    if not parts or not parts[0].startswith("/"):
        return None, ""
    cmd = parts[0].split("@")[0].lower()
    arg = parts[1].strip() if len(parts) > 1 else ""
    return cmd, arg


def format_result(title, result, max_chars=3500):
    if result.get("isError"):
        return f"{title}\n查詢失敗：{result['content'][0]['text'][:500]}"
    data = result.get("structuredContent", {}).get("data", {})
    body = json.dumps(data, ensure_ascii=False, indent=1)
    return f"{title}\n{body[:max_chars]}"


def handle_command(client, text):
    cmd, arg = parse_command(text)
    if cmd == "/water":
        county = arg or "桃園市"
        r = client.call_tool("water_level_warnings", {"county": county, "limit": 10})
        return format_result(f"🌊 {county}水位警戒（示範門檻非官方，unknown 不代表安全）", r)
    if cmd == "/outage":
        county = arg or "桃園市"
        r = client.call_tool("utility_outages", {"county": county, "limit": 10})
        return format_result(f"🔌 {county}停水停電（查無不代表沒有）", r)
    if cmd == "/alerts":
        r = client.call_tool("ncdr_alerts", {"q": arg, "limit": 10})
        return format_result("⚠️ NCDR 即時防災警戒", r)
    if cmd == "/tools":
        tools = client.list_tools()
        lines = [f"MCP tools: {len(tools)}"]
        lines += [f"- {t['name']}" + ("" if t["annotations"]["readOnlyHint"] else "（寫入需確認）")
                  for t in tools]
        return "\n".join(lines)
    return "指令：/water [縣市]、/outage [縣市]、/alerts [關鍵字]、/tools"


def telegram_api(token, method, payload):
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/{method}",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=40) as resp:
        return json.load(resp)


def main() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    allowed = allowed_chat_ids()
    if not token or not allowed:
        print("Set TELEGRAM_BOT_TOKEN and TELEGRAM_ALLOWED_CHAT_IDS first.", file=sys.stderr)
        return 2
    client = McpClient()
    offset = 0
    print("bot polling…", file=sys.stderr)
    while True:
        updates = telegram_api(token, "getUpdates", {"offset": offset, "timeout": 30})
        for upd in updates.get("result", []):
            offset = upd["update_id"] + 1
            msg = upd.get("message") or {}
            chat_id = (msg.get("chat") or {}).get("id")
            if chat_id not in allowed:
                continue  # whitelist only; silently ignore others
            reply = handle_command(client, msg.get("text", ""))
            telegram_api(token, "sendMessage", {"chat_id": chat_id, "text": reply[:4096]})


if __name__ == "__main__":
    raise SystemExit(main())
