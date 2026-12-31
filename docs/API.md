# API / 工具文件 — taiwan-gov-data-mcp

台灣政府開放資料 MCP Server · Creator: HHHuang · MIT · Transport: stdio JSON-RPC 2.0（newline-delimited）

本文件列出全部 41 個 MCP tools 的參數與回傳。每個工具回傳含 `structuredContent.collector` 統一收集器標示（tw-collector/1：證據實測/衛星/模型/登錄/統計/混合/cannot_judge、datum、unit、quality）並宣告 `outputSchema`；衛星目前無來源、明示 cannot_judge 不假造。`water_hub_catalog`/`water_hub_sources`/`water_hub_points` 直連 taiwan-water-hub（8936）統一收集器。詳見 [COLLECTOR.md](COLLECTOR.md)。協定層（initialize/tools/list/tools/call/resources/prompts）見 [../mcp/README.md](../mcp/README.md)。

## 共通回傳格式 / Common result format

成功與上游錯誤都回 MCP tool result：

```json
{
  "content": [{"type": "text", "text": "{\"source\": \"...\", \"http_status\": 200, \"data\": { ... }}"}],
  "structuredContent": {"source": "water_level http://127.0.0.1:8917/api/dashboard", "http_status": 200, "data": {}},
  "isError": false
}
```

- `data` 為上游 JSON 原樣（中央機關 XML 來源已轉為 JSON 物件）；非 JSON 回傳為文字。
- `http_status >= 400` 或連線失敗時 `isError=true`，訊息含來源與原因；**不假造資料**。
- 文字超過 60,000 字截斷並附 `[truncated ...]`，`structuredContent` 改為 `{source,http_status,truncated:true}`；請以 `county/q/limit` 縮小查詢。
- `limit` 參數一律 clamp 至各工具上限；未知參數由 schema `additionalProperties:false` 宣告（host 端驗證）。

## 工具表 / Tools

### 目錄與通用（唯讀）

| Tool | 參數 | 回傳 data |
|---|---|---|
| `gov_services_catalog` | `probe_health?` bool | `{services[{id,name_zh,name_en,default_port,base_url,health_path,url_env_override,health?}], central_apis[], note_*}` |
| `gov_service_health` | `service` enum（必填） | 該服務 health JSON |
| `gov_service_get` | `service` enum、`path`（`/api/*` 或 `/health`）、`query?` object | 該端點回傳原樣。路徑僅允許 `[A-Za-z0-9/._-]`、禁 `..` |

服務 id：`water_data`(8901)、`water_quality`(8903, health 在 `/health`)、`water_use`(8906)、`flood_impact`(8907)、`groundwater`(8908)、`road_safety`(8914)、`sewer_connection`(8915)、`water_level`(8917)、`utility_outage`(8920)、`bus`(8921)、`bike`(8922)、`hillside`(8923)、`dashboard`(8925)。覆寫 URL：`GOV_MCP_URL_<ID大寫>`（預設僅 localhost）。

### 本機套件專用工具（唯讀）

| Tool | 上游 | 參數 | 回傳重點 |
|---|---|---|---|
| `water_level_dashboard` | 8917 `/api/dashboard` | — | 等級站數/縣市彙總/最接近警戒；示範門檻非官方 |
| `water_level_stations` | 8917 `/api/stations` | `county?,level?(normal\|watch\|warning\|danger\|unknown),q?,limit=100` | `stations[]` 含 level/level_basis；unknown 不代表安全 |
| `water_level_warnings` | 8917 `/api/warning-stations` | `county?,limit=100` | 注意以上站清單 |
| `utility_outages` | 8920 `/api/outages` | `kind?(water\|power),provider?(taiwater\|taipei_water\|taipower),county?,district?,q?,status?,days=14,limit=50` | `outages[]`；查無不代表無停水停電 |
| `utility_address_check` | 8920 `/api/address-check` | `q`（必填 ≥2 字）,`days=14` | `matches[]`＋官方查詢指引 |
| `bus_routes` | 8921 `/api/routes` | `city?,q?,limit=50` | 路線清單 |
| `bus_stops` | 8921 `/api/stops` | `city?,q?,limit=50` | 站牌清單 |
| `bus_nearby` | 8921 `/api/nearby` | `city?,lat,lon,radius=800` | 附近站牌＋ETA |
| `bus_realtime` | 8921 `/api/realtime` | `city?,route_id?,limit=50` | 即時車輛位置（可用範圍以回傳為準） |
| `bike_stations` | 8922 `/api/stations` | `city?,q?,district?,only_rent?,only_return?,limit=50` | 站點＋可借/可還 |
| `bike_nearby` | 8922 `/api/nearby` | `city?,lat,lon,radius=800,limit=20` | 鄰近站點 |
| `bike_summary` | 8922 `/api/summary` | `city?` | 站數/可借/可還彙總 |
| `hillside_summary` | 8923 `/api/summary` | — | 潛勢溪流/崩塌/警戒值計數 |
| `hillside_alerts` | 8923 `/api/alerts` | — | 土石流/大規模崩塌即時警戒 |
| `hillside_debris` | 8923 `/api/debris` | `county?,q?,limit=50` | 潛勢溪流＋警戒雨量值 |
| `groundwater_realtime` | 8908 `/api/realtime` | `county?,q?,limit=50` | IoW 即時地下水位站 |
| `groundwater_wells` | 8908 `/api/wells` | `county?,zone?,status?,q?,limit=50` | 觀測井清單 |
| `dashboard_overview` | 8925 `/api/dashboard` | `bus_city?,bike_city?,weather_county?` | 跨套件 sections；離線標 offline |
| `dashboard_address` | 8925 `/api/address` | `q`（必填）,`radius=800` | 地址跨套件 sections |
| `water_data_reservoirs` | 8901 `/api/reservoir` | `q?,limit=20` | `reservoirs[]` 蓄水率低到高 |
| `water_data_river_level` | 8901 `/api/river-level` | `county?,q?,limit=50` | 統一格式水位站 |

各上游欄位定義以該套件 `docs/API.md` 為準；本 MCP 不改寫欄位（中央 XML 來源除外）。

### 中央機關工具（唯讀，openWorldHint=true）

| Tool | 上游 | 金鑰 | 參數 | 回傳 data |
|---|---|---|---|---|
| `ncdr_alerts` | `alerts.ncdr.nat.gov.tw/RssAtomFeed.ashx` | 免 | `q?,limit=20` | `{total_matched,returned,alerts[{title,summary,updated,id,link}],note_*}` |
| `wra_iow_river_stations` | `iot.wra.gov.tw/river/stations` | 免 | `county?,q?,limit=50` | `{total_stations_upstream,total_matched,returned,stations[{station_id,name,county,town,basin,lat,lon,admin,measurements[{name,value,unit,timestamp}]}],note_*}` |
| `nlsc_town_village_at` | `api.nlsc.gov.tw/other/TownVillagePointQuery/{lon}/{lat}` | 免 | `lon,lat`（台灣範圍） | `{county_code,county,town_code,town,village_code,village}` |
| `data_gov_tw_dataset` | `data.gov.tw/api/v2/rest/dataset/{id}` | 免 | `dataset_id`（數字，如 6564） | 平台詮釋資料 JSON 原樣 |
| `cwa_dataset` | `opendata.cwa.gov.tw/api/v1/rest/datastore/{dataset}` | `CWA_API_KEY` env | `dataset`(F-C0032-001\|O-A0001-001\|O-A0002-001),`location_name?,limit=10` | CWA JSON 原樣；未設金鑰回 isError 說明 |
| `moenv_air_quality` | `data.moenv.gov.tw/api/v2/aqx_p_432` | `MOENV_API_KEY` env | `county?,limit=20` | 環境部 JSON 原樣；未設金鑰回 isError 說明 |

### DuckDB 唯讀 SQL（v1.1.0，readOnlyHint=true，bundled、in-memory）

| Tool | 參數 | 回傳 data |
|---|---|---|
| `duckdb_query` | `sql`（必填，單一 SELECT/WITH）、`params?` array（`?` placeholder，null/boolean/number/string，≤100）、`max_rows?` int（預設 100，硬上限 1000）、`allowed_dir?` string、`timeout_secs?` int（預設 30，1–120） | `{engine,columns[],row_count,max_rows,truncated,files[],rows[{欄位:值}],note_zh,note_en}` |
| `duckdb_describe_file` | `path`（必填，明確本機路徑）、`allowed_dir?`、`preview_rows?` int（預設 5，0–50） | `{engine,path,format,size_bytes,columns[],row_count,preview_rows[],note_*}` |

SQL 安全白名單（fail-closed）：

- 僅單一敘述、首字 `SELECT`/`WITH`（WITH 須含 SELECT）；`INSERT/UPDATE/DELETE/DROP/CREATE/ALTER/ATTACH/DETACH/COPY/LOAD/INSTALL/PRAGMA/EXPORT/INTO` 等寫入/管理關鍵字拒絕（字串常值與註解先遮罩再掃描，第二敘述/分號拒絕）。
- 檔案僅 `read_csv/read_csv_auto/csv_scan/read_parquet/parquet_scan/read_json/read_json_auto/read_json_objects/read_ndjson*` 與 `FROM 'file'`，副檔名限 `csv/tsv/parquet/json/ndjson/jsonl`（可加 `.gz/.zst`）；`read_text/read_blob/glob/getenv/*_scan`（白名單外）等危險函式拒絕，檔案函式首參數須為路徑字串常值或 `?`。
- 路徑限制：操作者 `GOV_MCP_DUCKDB_ALLOWED_DIRS`（冒號分隔）優先，否則參數 `allowed_dir`，兩者皆無時僅明確路徑；URL（http/s3/…）、glob（`*?[{`）、`~` 展開拒絕；系統/敏感路徑（`/etc /proc /sys /dev /root /usr /var` 非 tmp、`~/.ssh ~/.config ~/.gnupg ~/.aws ~/.cargo`、`.env`/credential/secret/token/password/`*.key/*.pem/*.kdbx`）永遠拒絕；路徑 canonicalize（解 symlink）後檢查。
- DuckDB 本身：in-memory、extension autoinstall/autoload 關閉、community/unsigned extension 關閉、無檔案引用時 `enable_external_access=false`、有檔案時 `allowed_directories` 鎖定已驗證目錄＋`lock_configuration`、`max_memory 512MB`、threads 4、逾時 interrupt 中斷。查詢不寫入任何檔案、不修改來源檔。
- 值一律以 `params` + `?` 參數化綁定（不做字串拼接）；`$1`/dollar-quoting 不支援。保留字欄位名請用雙引號識別字（如 `"use"`）。

範例 / Example：

```json
{"name":"duckdb_describe_file","arguments":{"path":"/data/stations.csv","allowed_dir":"/data"}}
{"name":"duckdb_query","arguments":{"sql":"SELECT county, avg(level) AS avg_level FROM read_csv_auto('/data/stations.csv') WHERE county = ? GROUP BY county","params":["桃園市"],"max_rows":100,"allowed_dir":"/data"}}
{"name":"duckdb_query","arguments":{"sql":"SELECT * FROM read_parquet(?) LIMIT 10","params":["/data/rain.parquet"]}}
```

English: read-only DuckDB (bundled, in-memory). Single SELECT/WITH only; write/admin keywords, dangerous functions, URLs, globs and sensitive paths are rejected. Local CSV/Parquet/JSON under `GOV_MCP_DUCKDB_ALLOWED_DIRS` / `allowed_dir` / an explicit non-sensitive path. Bound `?` params, `max_rows` default 100 (hard cap 1000, `truncated` flag), memory/thread/timeout caps. Queries never write files or modify sources.

### ⚠️ 寫入工具（唯一，readOnlyHint=false）

| Tool | 參數 | 行為 |
|---|---|---|
| `gov_service_write` | `service`(dashboard\|water_level)、`method`(POST\|DELETE)、`path`、`body?` object、`confirm` bool（必填） | `confirm != true` → 回 isError 且**不送出任何請求**。路徑白名單：`/api/subscriptions`、`/api/thresholds`、`/api/flood-sensors`、`/api/bookmarks`（DELETE 可加 `/{id}`）。`/api/keys` 永不允許。`GOV_MCP_READ_ONLY=1` 時一律拒絕。body 格式見目標套件 docs/API.md |

Agent 使用規範：呼叫寫入前，先把 service/method/path/body 完整呈現給使用者並取得明確確認，才帶 `confirm=true`；不要自動重試寫入。

## Resources / Prompts

- Resources：`gov://services`（目錄 JSON）、`gov://tools`（工具清單 JSON）、`gov://limitations`（限制聲明 Markdown）
- Prompts：`taiwan_water_situation{county?}`、`address_impact_check{address}`

## 環境變數 / Environment

`GOV_MCP_URL_<ID>`、`GOV_MCP_ALLOW_REMOTE=1`、`GOV_MCP_READ_ONLY=1`、`GOV_MCP_TIMEOUT_SECS`（預設 30）、`GOV_MCP_DUCKDB_ALLOWED_DIRS`（冒號分隔）、`GOV_MCP_DUCKDB_TIMEOUT_SECS`（預設 30）、`CWA_API_KEY`、`MOENV_API_KEY`。金鑰不儲存、不回傳，經權限 600 curl 設定檔傳遞。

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

## Local AI features / 本機 AI 功能（批次 2）

- `GET /api/ai/status` · `POST /api/ai/start|stop|task` — summary/classify/qa/anomaly/report_draft, local Ollama qwen first (confidence ≥0.80), cloud escalation only on low confidence/complex and never for confidential/personal data; no cloud key = `cannot_judge`; high risk requires human confirmation; load-adaptive model/concurrency/timeout; start/stop toggles this service's gate only. See `docs/AI.md`.
- MCP: tools `ai_status`/`ai_task`/`ai_start`/`ai_stop`（gov-data-mcp）。
