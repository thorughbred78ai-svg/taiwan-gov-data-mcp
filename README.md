# Taiwan Gov Data MCP — 41 government-data tools for your AI agent

Part of the Taiwan disaster-resilience & civic-tech open-data suite (government open data for AI agents). See [Taiwan Disaster Resilience & Civic Tech Open Data](https://thorughbred78ai-svg.github.io/resilience.html). `cannot_judge` never means safe.

<!-- hh-flagship-demo-v1 -->
> **Static hosted demo:** [https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-data-mcp](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-data-mcp) — screenshot + synthetic sample output, no backend/live data. **Local trial:** `cargo build --release` (stdio MCP)

> **Pain point:** AI agents cannot answer live Taiwan questions (flood levels, outages, buses, alerts). This real Rust MCP server wraps 14 local Taiwan open-data packages plus keyless central-agency APIs into **41 MCP tools** (incl. read-only DuckDB SQL over local CSV/Parquet/JSON) for Claude Desktop, Cursor and VS Code.

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp && cd taiwan-gov-data-mcp && cargo build --release`

![screenshot](docs/screenshot.png)

Client setup (Claude Desktop / Cursor / VS Code): [docs/CLIENT-SETUP.md](docs/CLIENT-SETUP.md)

## Use cases / When to use

- Let Claude Desktop, Cursor or VS Code answer live Taiwan questions (flood levels, outages, buses, alerts).
- Query Taiwan government open data from an AI agent without writing API glue code.
- Run read-only DuckDB SQL over local CSV, Parquet or JSON files from your agent.
- Prototype Taiwan civic-tech agents locally, with write tools gated by confirmation.

Not for: Not an official government service; some tools need your own API keys or local companion packages, and missing data is cannot_judge, never fabricated.

## Architecture

![Taiwan Gov Data MCP architecture: MCP hosts such as Claude Desktop, Cursor and VS Code call a Rust stdio JSON-RPC server exposing 42 tools plus read-only DuckDB SQL, wrapping 14 local Taiwan open-data packages, keyless central-agency APIs and local data files.](docs/architecture.png)

<details>
<summary>Architecture diagram source (Mermaid)</summary>

```mermaid
flowchart LR
  HOST[MCP hosts: Claude Desktop / Cursor / VS Code] --> MCP[Rust MCP server: 42 tools]
  MCP --> LOCAL[14 local Taiwan packages]
  MCP --> AGENCY[Keyless central-agency APIs]
  MCP --> DUCK[DuckDB read-only SQL on local files]
```

</details>


![stdio demo](docs/demo.gif)

*Demo GIF: real local stdio session (`tools/list` → 42 tools, read-only DuckDB query). Synthetic query, no keys, no live agency data.*

**English docs:** [Tool examples (all 41)](docs/TOOL-EXAMPLES.md) · [Directory submissions](docs/DIRECTORY-SUBMISSIONS.md)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Showcase](https://thorughbred78ai-svg.github.io/) · [All projects](https://github.com/thorughbred78ai-svg)

---
# 台灣政府開放資料 MCP Server（taiwan-gov-data-mcp）

[繁體中文](#繁體中文) | [English](#english) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-gov-data-mcp)](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp/releases) [![Rust](https://img.shields.io/badge/Rust-stdio%20JSON--RPC-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![MCP](https://img.shields.io/badge/MCP-2025--03--26-blue)](https://modelcontextprotocol.io/) [![Taiwan Water Open Series](https://img.shields.io/badge/Taiwan%20Water-Open%20Series-0d6e9f)](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) [![thorughbred78ai-svg/taiwan-gov-data-mcp MCP server](https://glama.ai/mcp/servers/thorughbred78ai-svg/taiwan-gov-data-mcp/badges/score.svg)](https://glama.ai/mcp/servers/thorughbred78ai-svg/taiwan-gov-data-mcp)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25894027.svg)](https://doi.org/10.5281/zenodo.25894027)

![工具清單截圖 Screenshot](docs/screenshot.png)

**真正的 MCP Server**（stdio、newline-delimited JSON-RPC 2.0），不是 HTTP wrapper 說明文件。把本機台灣水資源/民生套件 API 與中央機關公開 API 包成 **41 個 MCP tools（38 唯讀＋3 寫入/閘門需注意）**，含 DuckDB 唯讀 SQL 查本機 CSV/Parquet/JSON，另提供 resources 與 prompts，給 Claude Desktop、Cursor、VS Code 等 MCP host 直接呼叫。

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp.git && cd taiwan-gov-data-mcp && cargo build --release`，再把 `target/release/taiwan-gov-data-mcp` 填入 MCP host 設定（見下方範例）。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp/releases)。需求：系統 `curl`。

創作者：HHHuang。授權：MIT（見 LICENSE）。無 header logo、無金鑰、無個人資料。

- MCP Registry name: `mcp-name: io.github.thorughbred78ai-svg/taiwan-gov-data-mcp`

> **非官方整合工具。** 防災、停水停電、交通決策以主管機關最新公告為準，緊急狀況撥打 119。水位示範門檻非官方警戒；「無法判讀」與查無資料都不代表安全。程式/AI 輸出須經專業判斷，不得作為行政處分或正式警戒之唯一依據。

## 整合來源

### 本機姊妹套件（127.0.0.1，可用 `GOV_MCP_URL_<ID>` 覆寫）

| id | 套件 | 預設埠 | 代表工具 |
|---|---|---|---|
| `water_level` | 台灣水位警戒/淹水感測 | 8917 | `water_level_dashboard/stations/warnings` |
| `utility_outage` | 台灣停水停電查詢 | 8920 | `utility_outages`、`utility_address_check` |
| `bus` | 台灣公車資訊 | 8921 | `bus_routes/stops/nearby/realtime` |
| `bike` | 台灣公共自行車 | 8922 | `bike_stations/nearby/summary` |
| `hillside` | 台灣山坡地保育/土石流 | 8923 | `hillside_summary/alerts/debris` |
| `groundwater` | 台灣地下水 | 8908 | `groundwater_realtime/wells` |
| `dashboard` | 台灣開放資料儀表板 | 8925 | `dashboard_overview/address` |
| `water_data` | 台灣水資源資料 | 8901 | `water_data_reservoirs/river_level` |
| `water_quality` / `water_use` / `flood_impact` / `road_safety` / `sewer_connection` | 水質/用水/淹水影響/道安/污水接管 | 8903/8906/8907/8914/8915 | `gov_service_get` 通用唯讀 |

### 中央機關公開 API（直連）

| 工具 | 機關/來源 | 金鑰 | 2026-12-26 實測 |
|---|---|---|---|
| `ncdr_alerts` | 國家災害防救科技中心 NCDR 即時防災警戒 | 免 | 200，Atom feed 解析 |
| `wra_iow_river_stations` | 水利署水資源物聯網 IoW 河川/區排水位 | 免 | 200，1,712 站 |
| `nlsc_town_village_at` | 國土測繪中心 NLSC 座標查鄉鎮村里 | 免 | 200 |
| `data_gov_tw_dataset` | 政府資料開放平臺 data.gov.tw 詮釋資料 | 免 | 200（dataset/6564） |
| `cwa_dataset` | 中央氣象署開放資料（天氣預報/氣象站/雨量站） | 需 `CWA_API_KEY` | 無金鑰 401，未設定回明確錯誤 |
| `moenv_air_quality` | 環境部空氣品質 AQI（aqx_p_432） | 需 `MOENV_API_KEY` | 無金鑰回「api_key 不存在」 |

## 工具清單（41）

完整參數/回傳見 [docs/API.md](docs/API.md)；協定與 host 設定見 [mcp/README.md](mcp/README.md)。

- 目錄/通用（唯讀）：`gov_services_catalog`（可探測 health）、`gov_service_health`、`gov_service_get`（任一本機 `/api/*` 唯讀 GET，路徑白名單）
- 水位（8917）：`water_level_dashboard`、`water_level_stations`、`water_level_warnings`
- 停水停電（8920）：`utility_outages`、`utility_address_check`
- 公車（8921）：`bus_routes`、`bus_stops`、`bus_nearby`、`bus_realtime`
- 自行車（8922）：`bike_stations`、`bike_nearby`、`bike_summary`
- 山坡地（8923）：`hillside_summary`、`hillside_alerts`、`hillside_debris`
- 地下水（8908）：`groundwater_realtime`、`groundwater_wells`
- 儀表板（8925）：`dashboard_overview`、`dashboard_address`
- 水資源資料（8901）：`water_data_reservoirs`、`water_data_river_level`
- 統一收集器（8936）：`water_hub_catalog`（tw-collector/1 契約/來源目錄）、`water_hub_sources`、`water_hub_points`（每筆證據/datum/unit/quality）
- 中央機關：`ncdr_alerts`、`wra_iow_river_stations`、`nlsc_town_village_at`、`data_gov_tw_dataset`、`cwa_dataset`、`moenv_air_quality`
- DuckDB 唯讀 SQL（v1.1.0，bundled、in-memory）：`duckdb_query`（僅單一 SELECT/WITH；`read_csv_auto`/`read_parquet`/`read_json_auto` 查本機 CSV/Parquet/JSON；`params` 以 `?` 參數化；`max_rows` 預設 100、上限 1000）、`duckdb_describe_file`（欄位/列數/預覽）。寫入/ATTACH/COPY/LOAD/PRAGMA、URL、glob、系統敏感路徑一律拒絕；路徑須在 `allowed_dir`/`GOV_MCP_DUCKDB_ALLOWED_DIRS` 內或為明確非敏感路徑。範例：`SELECT county, count(*) AS n FROM read_csv_auto('/data/stations.csv') GROUP BY county`
- ⚠️ 寫入（唯一）：`gov_service_write` — `annotations.readOnlyHint=false`，必須先取得使用者確認並帶 `confirm=true`，否則不送出任何請求；僅白名單端點（訂閱/門檻/淹水感測/書籤），`/api/keys` 永不經 MCP 寫入；`GOV_MCP_READ_ONLY=1` 完全停用。

每個唯讀工具標 `readOnlyHint=true, idempotentHint=true`；中央機關工具另標 `openWorldHint=true`。回傳 MCP 標準格式：`content[{type:text}]`（JSON 文字）＋ `structuredContent{source,http_status,data,collector}`，錯誤 `isError=true`；超長回傳截斷於 60,000 字並標 `truncated`，請以 county/q/limit 縮小查詢。

另提供 resources（`gov://services`、`gov://tools`、`gov://collector-schema`、`gov://limitations`）與 prompts（`taiwan_water_situation`、`address_impact_check`）。

## MCP host 設定範例

```json
{
  "mcpServers": {
    "taiwan-gov-data": {
      "command": "/path/to/taiwan-gov-data-mcp",
      "args": [],
      "env": {
        "CWA_API_KEY": "（選填）你的氣象署金鑰",
        "MOENV_API_KEY": "（選填）你的環境部金鑰"
      }
    }
  }
}
```

金鑰只從環境變數讀取、不儲存、不回傳；經權限 600 的 curl 設定檔傳遞，不出現在命令列。申請：CWA <https://opendata.cwa.gov.tw/>、環境部 <https://data.moenv.gov.tw/>。

## 環境變數

| 變數 | 說明 |
|---|---|
| `GOV_MCP_URL_<ID大寫>` | 覆寫本機服務 URL（預設只接受 localhost） |
| `GOV_MCP_ALLOW_REMOTE=1` | 允許覆寫為遠端 URL（預設拒絕，防 SSRF 誤用） |
| `GOV_MCP_READ_ONLY=1` | 完全停用寫入工具 |
| `GOV_MCP_TIMEOUT_SECS` | 上游逾時秒數（預設 30，範圍 5–120） |
| `GOV_MCP_DUCKDB_ALLOWED_DIRS` | DuckDB 允許讀取目錄（冒號分隔，操作者設定，優先於參數 `allowed_dir`） |
| `GOV_MCP_DUCKDB_TIMEOUT_SECS` | DuckDB 查詢逾時秒數（預設 30，範圍 1–120，逾時中斷） |
| `CWA_API_KEY` / `MOENV_API_KEY` | 選填，使用者自備 |

## 測試

```bash
cargo test                      # 單元測試（工具數/寫入標示/協定/解析）
cargo build --release
python3 tests/mcp_stdio.py      # 協定實測：initialize/tools/list/tools/call/resources/prompts
./target/release/taiwan-gov-data-mcp --list-tools
python3 examples/mcp_client.py  # 最小 MCP client 範例
```

## Telegram Bot 範例

[`telegram/`](telegram/) 提供 Python 標準函式庫 Bot 範例：以子程序啟動本 MCP server 並經 JSON-RPC 查詢（`/water`、`/outage`、`/alerts`），展示 MCP 工具的另一種消費方式。Bot token 只放環境變數、白名單 chat 才能查詢，附離線 mock 測試。

## 限制

- 本機套件未啟動時工具回明確錯誤、不假造資料；socket activation 服務首次呼叫可能較慢（逾時預設 30 秒）。
- 公車/自行車即時資料範圍與金鑰需求以各套件回傳為準（例如 TDX 訪客額度用盡時上游回 401，工具原樣回報）。
- CWA/環境部工具需使用者自備金鑰；本專案未以真實金鑰驗證該兩工具的成功回傳（僅驗證無金鑰錯誤路徑與端點存在）。
- stdio transport only（不綁網路埠）；需要 HTTP transport 的 host 請自行以標準 MCP proxy 包裝。
- 上游資料正確性、更新頻率與授權以各機關/套件說明為準。

---

- `taiwan_procurement_check`：採購法檢核 × WTO GPA 適用判定（本機 procurement-radar 8930，唯讀，非法律意見）

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-gov-data-mcp)](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp/releases) [![Rust](https://img.shields.io/badge/Rust-stdio%20JSON--RPC-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![MCP](https://img.shields.io/badge/MCP-2025--03--26-blue)](https://modelcontextprotocol.io/) [![thorughbred78ai-svg/taiwan-gov-data-mcp MCP server](https://glama.ai/mcp/servers/thorughbred78ai-svg/taiwan-gov-data-mcp/badges/score.svg)](https://glama.ai/mcp/servers/thorughbred78ai-svg/taiwan-gov-data-mcp)

A **real MCP server** (stdio, newline-delimited JSON-RPC 2.0) — not an HTTP-wrapper write-up. It exposes local Taiwan water/livelihood package APIs plus central-agency public APIs as **41 MCP tools (36 read-only + 1 confirmation-gated write)**, plus resources and prompts, for Claude Desktop, Cursor, VS Code and other MCP hosts.

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp.git && cd taiwan-gov-data-mcp && cargo build --release`, then point your MCP host at `target/release/taiwan-gov-data-mcp` (config example above). Prebuilt Linux x86_64 binary in [Releases](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp/releases). Requires system `curl`.

Creator: HHHuang. License: MIT OR Apache-2.0. No header logo, no keys, no personal data.

> **Unofficial integration.** Follow the latest official announcements for disaster/outage/transport decisions; call 119 in an emergency. Demo water-level thresholds are not official warnings; "unknown" and no-match results never mean safe. AI output requires professional judgement and must not be the sole basis for administrative action.

### Sources

Local sister packages on 127.0.0.1 (override with `GOV_MCP_URL_<ID>`): water-level alert 8917, utility outage 8920, bus 8921, bike 8922, hillside/debris-flow 8923, groundwater 8908, open dashboard 8925, water data 8901, plus water quality/use, flood impact, road safety and sewer packages via the generic read-only tool.

Central-agency APIs, called directly: NCDR disaster alerts, WRA IoW river/drainage levels, NLSC coordinate→town/village, and data.gov.tw dataset metadata are keyless (verified 200 on 2026-12-26); CWA weather and MOENV air quality require the user's own `CWA_API_KEY` / `MOENV_API_KEY` environment variables and return explicit errors when unset — nothing is fabricated.

### Tools (41)

See [docs/API.md](docs/API.md) for parameters/returns and [mcp/README.md](mcp/README.md) for protocol/host setup. Groups: catalog/generic (`gov_services_catalog`, `gov_service_health`, `gov_service_get`), water level, outages, bus, bike, hillside, groundwater, dashboard, reservoirs/river levels, six central-agency tools, two read-only DuckDB SQL tools (`duckdb_query` — single SELECT/WITH only over local CSV/Parquet/JSON via `read_csv_auto`/`read_parquet`/`read_json_auto`, bound `?` params, `max_rows` default 100 / hard cap 1000, path restrictions via `allowed_dir`/`GOV_MCP_DUCKDB_ALLOWED_DIRS`, URLs/globs/sensitive paths rejected; `duckdb_describe_file` — columns/row count/preview), and the single write tool `gov_service_write` (`readOnlyHint=false`; requires explicit user confirmation via `confirm=true`, allowlisted endpoints only, `/api/keys` never writable, `GOV_MCP_READ_ONLY=1` disables it entirely). Read-only tools carry `readOnlyHint=true`; central tools also `openWorldHint=true`. Results use standard MCP `content` + `structuredContent{source,http_status,data,collector}`, `isError` on failure, truncated at 60,000 chars with a `truncated` flag. Resources: `gov://services`, `gov://tools`, `gov://collector-schema`, `gov://limitations`. Prompts: `taiwan_water_situation`, `address_impact_check`.

### Limitations

Offline local services return explicit errors (never fabricated data); socket-activated services may be slow on first call. Bus/bike realtime coverage and key requirements follow each package's own response (e.g. upstream 401 when TDX guest quota is exhausted is reported as-is). CWA/MOENV success paths were not verified with real keys — only endpoint existence and the no-key error path. stdio transport only; use a standard MCP proxy if your host needs HTTP.

## Desktop companion (Tauri) / 桌面伴隨程式

v1.1.0 adds a Tauri desktop companion (`taiwan-gov-data-mcp-desktop` in the
GitHub Release): it lists the 41 tools with search and shows the MCP client
config to copy. The MCP server itself remains stdio JSON-RPC and binds no
network port; install it with `cargo install taiwan-gov-data-mcp`.
Linux desktop needs WebKitGTK 4.1 / GTK 3.

v1.1.0 新增 Tauri 桌面伴隨程式（GitHub Release 的
`taiwan-gov-data-mcp-desktop`）：可搜尋列出 41 個工具並複製 MCP 用戶端
設定。MCP 本體仍為 stdio JSON-RPC、不綁網路埠；以
`cargo install taiwan-gov-data-mcp` 安裝。Linux 桌面需 WebKitGTK 4.1 / GTK 3。

## Unified collector / 統一收集器 (`tw-collector/1`)

Every tool result carries `structuredContent.collector` evidence
（實測 observed / 衛星 satellite / 模型 model / 登錄 registry /
統計 statistics / 混合 mixed / 無法判讀 cannot_judge), datum, unit
and quality labels, and every tool declares an `outputSchema`.
Satellite has no integrated source yet and is declared
`cannot_judge`, never fabricated; river/groundwater station
datums and units vary and are not directly comparable.
`water_hub_catalog` / `water_hub_sources` / `water_hub_points`
proxy taiwan-water-hub (8936). See [docs/COLLECTOR.md](docs/COLLECTOR.md).

每個工具回傳都帶證據、基準、單位與品質標示並宣告
`outputSchema`；衛星目前無來源、明示 `cannot_judge` 不假造。

## PMTiles + six-language main copy (batch1, 2026-12-31)

- New read-only tool `pmtiles_archive_info` (41 tools total, 38 read-only):
  Range-probes the 127-byte header of a flagship PMTiles v3 archive
  (`geosecure` 8937 / `water_hub` 8936 / `gis_ai` 8931,
  `/pmtiles/{collection}.pmtiles`) and returns the download URL.
  Unreachable / unjudgeable archives return `cannot_judge`, never empty/safe.
- Six-language main copy: `GOV_MCP_LANG=zh-TW|en|ja|ko|fr|de` or
  `--lang <code>` selects the `initialize` instructions language.
  Partial translation: tool descriptions remain Traditional Chinese /
  English, labelled as such in the instructions.

## Local AI features / 本機 AI 功能

摘要/分類/問答/異常偵測/報告草稿，本機 Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載自動調整、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。Local-first AI tasks via ai-router/ai-guardrails; see docs/AI.md.

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
