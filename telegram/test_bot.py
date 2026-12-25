#!/usr/bin/env python3
"""Offline mock tests for telegram/bot.py (no network, no token)."""
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import bot


class FakeClient:
    def call_tool(self, name, arguments=None):
        return {
            "isError": False,
            "content": [{"type": "text", "text": "{}"}],
            "structuredContent": {"data": {"tool": name, "args": arguments}},
        }

    def list_tools(self):
        return [
            {"name": "ncdr_alerts", "annotations": {"readOnlyHint": True}},
            {"name": "gov_service_write", "annotations": {"readOnlyHint": False}},
        ]


def main():
    assert bot.parse_command("/water 桃園市") == ("/water", "桃園市")
    assert bot.parse_command("/alerts@SomeBot 豪雨") == ("/alerts", "豪雨")
    assert bot.parse_command("hello") == (None, "")

    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123, -456, junk"
    assert bot.allowed_chat_ids() == {123, -456}

    fake = FakeClient()
    assert "water_level_warnings" in bot.handle_command(fake, "/water")
    assert "utility_outages" in bot.handle_command(fake, "/outage 臺北市")
    assert "ncdr_alerts" in bot.handle_command(fake, "/alerts")
    tools = bot.handle_command(fake, "/tools")
    assert "gov_service_write（寫入需確認）" in tools

    err = {"isError": True, "content": [{"type": "text", "text": "offline"}]}
    assert "查詢失敗" in bot.format_result("x", err)
    print("telegram bot offline tests: OK")


if __name__ == "__main__":
    main()
