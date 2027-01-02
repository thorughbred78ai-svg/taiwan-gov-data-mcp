# Langflow components for Taiwan open data (MIT, HHHuang)

Four read-only custom components calling local APIs of the Taiwan open-data
suite. No embedded keys; `cannot_judge` in responses never means safe.

| Component | Default API | Purpose |
|---|---|---|
| Taiwan Water Data | water-hub `http://127.0.0.1:8936` | WRA water status, stats, drought indices |
| Taiwan Gov Data | water-hub `http://127.0.0.1:8936` | Source catalog, points, indicators |
| Taiwan Knowledge Base | ai-knowledge-base `http://127.0.0.1:8940` | Search / ask with citations |
| GeoSecure Query | geosecure `http://127.0.0.1:8937` | Dataset catalog, evidence schema |

## Install 安裝

Option A (components path): start Langflow with
`LANGFLOW_COMPONENTS_PATH=/path/to/langflow/components` (category folder
`taiwan/` inside), then restart Langflow; components appear in the sidebar.

Option B (paste): in Langflow drag a **Custom Component** onto the canvas,
open its code pane, paste a file from `components/taiwan/`, click
**Check & Save**.

Example flows in `flows/` are templates (Chat Input -> component ->
Chat Output). Import via the Langflow UI; if your version rejects a
template, recreate the three nodes manually. Flow import was not verified
against a live Langflow instance; component syntax and API calls were
verified locally.

## MCP instead of components

Prefer tools over components? Register `taiwan-gov-data-mcp` as an MCP
server in Langflow (Settings -> MCP Servers -> STDIO, command
`taiwan-gov-data-mcp`) — see `../docs/CLIENT-SETUP.md`.

台灣開放資料 Langflow 元件（MIT）：四個唯讀元件呼叫本機 API，無內嵌金鑰；
cannot_judge 不等安全。安裝方式如上（components path 或貼上程式碼）。
