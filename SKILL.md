---
name: taiwan-gov-data-mcp
description: "Taiwan government open-data MCP server (real stdio JSON-RPC server, 37 tools: 36 read-only + 1 confirmation-gated write, incl. read-only DuckDB SQL over local CSV/Parquet/JSON) integrating local Taiwan water/livelihood package APIs (water level 8917, utility outage 8920, bus 8921, bike 8922, hillside 8923, groundwater 8908, dashboard 8925) and central-agency public APIs (NCDR, WRA IoW, NLSC, data.gov.tw keyless; CWA/MOENV with user's own key env). 使用者要透過 MCP 查台灣水位警戒、停水停電、公車、自行車、土石流警戒、地下水、水庫、NCDR防災警戒、座標查鄉鎮村里、政府資料集詮釋資料、天氣或空氣品質時。Use for Taiwan water levels, outages, bus/bike, debris-flow alerts, groundwater, reservoirs, disaster alerts, geocoding to town/village, dataset metadata, weather or AQI via MCP."
---

# 台灣政府開放資料 MCP Server（taiwan-gov-data-mcp）

**Taiwan Government Open-Data MCP Server** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp

## 用途與觸發時機 / Purpose & when to use

真正的 MCP server（stdio JSON-RPC），37 tools（36 唯讀＋1 寫入需確認），含 DuckDB 唯讀 SQL 查本機 CSV/Parquet/JSON＋resources＋prompts。每個回傳含 structuredContent.collector 證據/datum/unit/quality 標示（tw-collector/1，衛星無來源明示 cannot_judge）；water_hub_* 直連水資源圖台 8936 統一收集器。整合本機套件（水位 8917/停水停電 8920/公車 8921/自行車 8922/山坡地 8923/地下水 8908/儀表板 8925/水資源資料 8901 等）與中央機關公開 API（NCDR/水利署 IoW/NLSC/data.gov.tw 免金鑰；CWA/環境部需自備金鑰環境變數）。

觸發：使用者要查台灣水位警戒、停水停電、公車/自行車、土石流警戒、地下水、水庫水情、NCDR 警戒、座標所在鄉鎮村里、data.gov.tw 資料集、天氣預報、空氣品質，或要把這些資料接進 MCP host。

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp.git
cd taiwan-gov-data-mcp && cargo build --release
./target/release/taiwan-gov-data-mcp --list-tools   # 37 tools
python3 tests/mcp_stdio.py                          # 協定實測
```

MCP host 設定（command 指向 binary 絕對路徑；選填 env `CWA_API_KEY`/`MOENV_API_KEY`/`GOV_MCP_READ_ONLY=1`）見 [mcp/README.md](mcp/README.md)。需求：系統 `curl`；本機工具需對應姊妹套件在 127.0.0.1 執行（或 socket activation）。

## 工具速查 / Tool quick reference

完整參數/回傳見 [docs/API.md](docs/API.md)。

| 群組 | Tools |
|---|---|
| 目錄/通用 | `gov_services_catalog`、`gov_service_health`、`gov_service_get` |
| 水位 8917 | `water_level_dashboard`、`water_level_stations`、`water_level_warnings` |
| 停水停電 8920 | `utility_outages`、`utility_address_check` |
| 公車 8921 | `bus_routes`、`bus_stops`、`bus_nearby`、`bus_realtime` |
| 自行車 8922 | `bike_stations`、`bike_nearby`、`bike_summary` |
| 山坡地 8923 | `hillside_summary`、`hillside_alerts`、`hillside_debris` |
| 地下水 8908 | `groundwater_realtime`、`groundwater_wells` |
| 儀表板 8925 | `dashboard_overview`、`dashboard_address` |
| 水資源 8901 | `water_data_reservoirs`、`water_data_river_level` |
| 中央機關 | `ncdr_alerts`、`wra_iow_river_stations`、`nlsc_town_village_at`、`data_gov_tw_dataset`、`cwa_dataset`、`moenv_air_quality` |
| DuckDB 唯讀 SQL | `duckdb_query`（SELECT/WITH 查本機 CSV/Parquet/JSON，`?` 參數化，max_rows≤1000）、`duckdb_describe_file`（欄位/列數/預覽） |
| ⚠️ 寫入 | `gov_service_write`（需使用者確認＋`confirm=true`） |

Resources：`gov://services`、`gov://tools`、`gov://limitations`。Prompts：`taiwan_water_situation`、`address_impact_check`。

## Agent 使用規範 / Agent rules

- 先 `gov_services_catalog{probe_health:true}` 或 `gov_service_health` 確認本機服務在線；離線回錯誤就如實回報、建議啟動該套件，**不要假造資料**。
- 水位 `unknown`/無法判讀、警戒或停水停電查無符合，**不得解讀為安全/沒有**；附資料時間、來源與非官方聲明。
- 寫入工具 `gov_service_write`：先完整呈現 service/method/path/body 取得使用者明確確認，才帶 `confirm=true`；不要自動重試。
- 金鑰只放 MCP host env（`CWA_API_KEY`/`MOENV_API_KEY`），不要寫入 repo 或對話；未設定時工具回明確錯誤，照實轉述申請方式。
- 回傳截斷（`truncated:true`）時以 county/q/limit 縮小查詢，不要臆測被截斷內容。
- DuckDB：先 `duckdb_describe_file` 看欄位再 `duckdb_query`；只寫 SELECT/WITH，檔案路徑用使用者指定目錄（`allowed_dir`）或明確路徑，值一律放 `params` 以 `?` 綁定，不要把使用者輸入拼進 SQL；被拒（URL/glob/敏感路徑/寫入關鍵字）就照實回報、不要繞過。
- AI 輸出須經專業判斷，不得作為行政處分或正式警戒之唯一依據；緊急狀況撥打 119。

## 限制 / Limitations

stdio only；公車/自行車即時範圍以各套件回傳為準；CWA/環境部成功路徑未以真實金鑰驗證（僅端點與無金鑰錯誤路徑）。詳見 README「限制」。
