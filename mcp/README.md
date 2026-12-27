# MCP 協定說明 / MCP Protocol — taiwan-gov-data-mcp

台灣政府開放資料 MCP Server · Creator: HHHuang · MIT

**本 repo 內建真正的 MCP server**（Rust 單一 binary，stdio transport），不是 wrapper 說明文件。工具清單與參數見 [../docs/API.md](../docs/API.md)。

This repo ships a real MCP server (single Rust binary, stdio transport), not wrapper documentation.

## 協定 / Protocol

- Transport：stdio，newline-delimited JSON-RPC 2.0（一行一訊息；支援 batch 陣列輸入，通知不回覆）。
- 協定版本：`2024-11-05` / `2025-03-26` / `2025-06-18`（initialize 時回應 client 提出的支援版本，否則 `2025-03-26`）。
- 方法：`initialize`、`ping`、`tools/list`、`tools/call`、`resources/list`、`resources/read`、`prompts/list`、`prompts/get`；`notifications/*` 不回覆；未知方法回 `-32601`，參數錯誤 `-32602`，JSON 解析錯誤 `-32700`。
- Capabilities：`tools`、`resources`、`prompts`（皆 `listChanged:false`）。
- 工具 annotations：唯讀工具 `readOnlyHint=true, idempotentHint=true`；中央機關工具 `openWorldHint=true`；唯一寫入工具 `gov_service_write` 為 `readOnlyHint=false, destructiveHint=true`，且需 `confirm=true`。
- 日誌只寫 stderr（實際上預設不輸出），stdout 只放 JSON-RPC，避免污染協定流。

## Host 設定 / Host configuration

先建置或下載 Release binary：

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp.git
cd taiwan-gov-data-mcp && cargo build --release
./target/release/taiwan-gov-data-mcp --list-tools   # 確認 33 個工具
```

Claude Desktop（`claude_desktop_config.json`）/ Cursor / VS Code 通用格式：

```json
{
  "mcpServers": {
    "taiwan-gov-data": {
      "command": "/absolute/path/to/taiwan-gov-data-mcp",
      "args": [],
      "env": {
        "GOV_MCP_READ_ONLY": "1",
        "CWA_API_KEY": "（選填）",
        "MOENV_API_KEY": "（選填）"
      }
    }
  }
}
```

- 只查詢、不寫入的部署建議設 `GOV_MCP_READ_ONLY=1`。
- 本機套件不在預設埠時以 `GOV_MCP_URL_<ID大寫>` 覆寫（預設只接受 localhost；遠端需 `GOV_MCP_ALLOW_REMOTE=1`）。
- 需求：系統 `curl`（上游 HTTP 以 curl 子程序執行，與姊妹套件一致）；DuckDB 已 bundled 進 binary，不需另裝。建議以 `GOV_MCP_DUCKDB_ALLOWED_DIRS=/your/data` 鎖定可讀目錄。

## 手動協定實測 / Manual protocol test

```bash
printf '%s\n%s\n%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"manual","version":"0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gov_services_catalog","arguments":{}}}' \
  | ./target/release/taiwan-gov-data-mcp
```

或跑完整實測腳本（含本機服務與中央 API 呼叫）：`python3 tests/mcp_stdio.py`。最小 client 範例：`python3 examples/mcp_client.py`。

## 安全模型 / Security model

- 唯讀優先：32/33 工具唯讀；DuckDB 工具（`duckdb_query`/`duckdb_describe_file`）僅 SELECT/WITH 查本機 CSV/Parquet/JSON，路徑受 `GOV_MCP_DUCKDB_ALLOWED_DIRS`/`allowed_dir` 限制，URL/glob/敏感路徑拒絕，extension autoload 關閉；寫入白名單＋`confirm=true`＋可全域停用；`/api/keys` 永不經 MCP 寫入。
- 通用 GET 路徑白名單（`/api/*`、字元限制、禁 `..`）；服務 URL 覆寫預設僅 localhost，防 SSRF 誤用。
- 金鑰僅讀環境變數（`CWA_API_KEY`/`MOENV_API_KEY`），不儲存、不回傳；URL/header 寫入權限 600 暫存 curl 設定檔，不出現在命令列（`ps` 看不到）。
- 不綁任何網路埠；MCP host 以子程序啟動，存取範圍即本機使用者權限。請勿把本 server 經網路 proxy 暴露到公網後仍啟用寫入工具。
- 資料誠實性：服務離線/上游錯誤回 `isError` 明確訊息，不假造；unknown/查無不代表安全（見 `gov://limitations` resource）。
