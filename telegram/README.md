# Telegram Bot 範例 / Telegram Bot Example

以子程序啟動 `taiwan-gov-data-mcp` 並經 MCP JSON-RPC（stdio）查詢的 Telegram Bot 範例（Python 標準函式庫）。Creator: HHHuang · MIT

Demonstrates consuming the MCP server from a Telegram bot over stdio JSON-RPC.

## 指令 / Commands

| 指令 | MCP tool | 說明 |
|---|---|---|
| `/water [縣市]` | `water_level_warnings` | 水位警戒清單（預設縣市見程式設定） |
| `/outage [縣市]` | `utility_outages` | 停水停電公告（預設縣市見程式設定） |
| `/alerts [關鍵字]` | `ncdr_alerts` | NCDR 即時防災警戒 |
| `/tools` | `tools/list` | 工具清單（寫入工具標示需確認） |

本範例只呼叫唯讀工具；寫入工具 `gov_service_write` 不經 Telegram 暴露。

## 設定與執行 / Setup

```bash
cargo build --release   # 先建置 MCP server（repo 根目錄）
export TELEGRAM_BOT_TOKEN='向 @BotFather 申請的 token'   # 只放環境變數，不入 repo
export TELEGRAM_ALLOWED_CHAT_IDS='你的chat_id'          # 白名單，逗號分隔；必填
# export GOV_MCP_BIN=/path/to/taiwan-gov-data-mcp        # 選填，預設 ../target/release/
python3 telegram/bot.py
```

- 只有白名單 chat 能查詢，其他訊息靜默忽略。
- Token 不寫入程式碼/repo/對話；建議放在權限 600 的 env 檔由 systemd `EnvironmentFile` 載入。
- 本機套件未啟動時 Bot 回查詢失敗訊息，不假造資料。

## 離線測試 / Offline test

```bash
python3 telegram/test_bot.py   # mock client，不需 token/網路
```
