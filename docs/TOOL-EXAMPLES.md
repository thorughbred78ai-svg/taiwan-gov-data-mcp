# Tool examples (English) — all 42 tools

One `tools/call` example per tool, verified against the live `tools/list`
output of the release binary on 2027-01-02 (42 tools: 38 read-only,
`gov_service_write` is the only write tool and requires `confirm=true`,
plus local-AI start/stop controls). Parameters are illustrative; see
[API.md](API.md) for full schemas. Local-service tools need the sister
package running on 127.0.0.1 (offline services return explicit errors,
never fabricated data). `cannot_judge` / unknown never means safe.

Send each example as the `params` of a JSON-RPC `tools/call` request over stdio:

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"nlsc_town_village_at","arguments":{"lon":121.3010,"lat":24.9936}}}
```

## `ai_status` — Local AI runtime status

```json
{"name": "ai_status", "arguments": {}}
```

## `ai_task` — Route a task to the local model with risk/sensitivity gates

```json
{"name": "ai_task", "arguments": {"task": "summarize", "text": "Summarize these station notes: ...", "sensitivity": "public", "risk": "low"}}
```

## `ai_start` — Start the local AI helper

```json
{"name": "ai_start", "arguments": {}}
```

## `ai_stop` — Stop the local AI helper

```json
{"name": "ai_stop", "arguments": {}}
```

## `gov_services_catalog` — List wrapped local services and central APIs

```json
{"name": "gov_services_catalog", "arguments": {"probe_health": true}}
```

## `gov_service_health` — Health of one wrapped service

```json
{"name": "gov_service_health", "arguments": {"service": "water_data"}}
```

## `gov_service_get` — Read-only GET passthrough to a wrapped service

```json
{"name": "gov_service_get", "arguments": {"service": "water_data", "path": "/api/reservoir", "query": {"limit": 5}}}
```

## `water_level_dashboard` — Water-level dashboard summary (demo thresholds, not official)

```json
{"name": "water_level_dashboard", "arguments": {}}
```

## `water_level_stations` — Water-level stations by county

```json
{"name": "water_level_stations", "arguments": {"county": "桃園市", "limit": 20}}
```

## `water_level_warnings` — Stations at watch level or above

```json
{"name": "water_level_warnings", "arguments": {"limit": 20}}
```

## `utility_outages` — Water/power outage notices

```json
{"name": "utility_outages", "arguments": {"kind": "water", "days": 14, "limit": 20}}
```

## `utility_address_check` — Check outage notices for an address keyword

```json
{"name": "utility_address_check", "arguments": {"q": "中壢區", "days": 14}}
```

## `bus_routes` — Bus routes by city/keyword

```json
{"name": "bus_routes", "arguments": {"city": "Taoyuan", "q": "1", "limit": 20}}
```

## `bus_stops` — Bus stops by keyword

```json
{"name": "bus_stops", "arguments": {"q": "中壢", "limit": 20}}
```

## `bus_nearby` — Nearby bus stops with ETA

```json
{"name": "bus_nearby", "arguments": {"lat": 24.9936, "lon": 121.301, "radius": 800}}
```

## `bus_realtime` — Realtime bus positions

```json
{"name": "bus_realtime", "arguments": {"city": "Taoyuan", "limit": 20}}
```

## `bike_stations` — YouBike stations with rent/return counts

```json
{"name": "bike_stations", "arguments": {"city": "Taoyuan", "only_rent": true, "limit": 20}}
```

## `bike_nearby` — Nearby bike stations

```json
{"name": "bike_nearby", "arguments": {"lat": 24.9936, "lon": 121.301, "radius": 800, "limit": 10}}
```

## `bike_summary` — Bike station summary

```json
{"name": "bike_summary", "arguments": {"city": "Taoyuan"}}
```

## `hillside_summary` — Debris-flow / landslide potential summary

```json
{"name": "hillside_summary", "arguments": {}}
```

## `hillside_alerts` — Current debris-flow alerts

```json
{"name": "hillside_alerts", "arguments": {}}
```

## `hillside_debris` — Potential debris-flow streams

```json
{"name": "hillside_debris", "arguments": {"county": "桃園市", "limit": 20}}
```

## `groundwater_realtime` — Realtime groundwater stations

```json
{"name": "groundwater_realtime", "arguments": {"county": "桃園市", "limit": 20}}
```

## `groundwater_wells` — Groundwater observation wells

```json
{"name": "groundwater_wells", "arguments": {"county": "桃園市", "limit": 20}}
```

## `dashboard_overview` — Cross-service dashboard overview

```json
{"name": "dashboard_overview", "arguments": {"weather_county": "桃園市"}}
```

## `dashboard_address` — Cross-service view around an address

```json
{"name": "dashboard_address", "arguments": {"q": "桃園市中壢區", "radius": 800}}
```

## `water_data_reservoirs` — Reservoir storage, lowest first

```json
{"name": "water_data_reservoirs", "arguments": {"limit": 10}}
```

## `water_data_river_level` — River level stations

```json
{"name": "water_data_river_level", "arguments": {"county": "桃園市", "limit": 20}}
```

## `ncdr_alerts` — NCDR realtime disaster alerts (keyless)

```json
{"name": "ncdr_alerts", "arguments": {"limit": 10}}
```

## `wra_iow_river_stations` — WRA IoW river/drainage stations (keyless)

```json
{"name": "wra_iow_river_stations", "arguments": {"county": "桃園市", "limit": 20}}
```

## `nlsc_town_village_at` — County/town/village at a coordinate (keyless)

```json
{"name": "nlsc_town_village_at", "arguments": {"lon": 121.301, "lat": 24.9936}}
```

## `data_gov_tw_dataset` — data.gov.tw dataset metadata (keyless)

```json
{"name": "data_gov_tw_dataset", "arguments": {"dataset_id": 6564}}
```

## `cwa_dataset` — CWA weather dataset (needs CWA_API_KEY env)

```json
{"name": "cwa_dataset", "arguments": {"dataset": "F-C0032-001", "location_name": "桃園市", "limit": 5}}
```

## `moenv_air_quality` — MOENV air quality AQI (needs MOENV_API_KEY env)

```json
{"name": "moenv_air_quality", "arguments": {"county": "桃園市", "limit": 10}}
```

## `water_hub_catalog` — Water Hub source catalogue (tw-collector/1)

```json
{"name": "water_hub_catalog", "arguments": {}}
```

## `water_hub_sources` — Water Hub sources with evidence metadata

```json
{"name": "water_hub_sources", "arguments": {}}
```

## `water_hub_points` — Water Hub points by category/county

```json
{"name": "water_hub_points", "arguments": {"category": "reservoir", "county": "桃園市", "limit": 20}}
```

## `pmtiles_archive_info` — PMTiles archive info from a wrapped service

```json
{"name": "pmtiles_archive_info", "arguments": {"service": "water_hub"}}
```

## `duckdb_query` — Read-only DuckDB SQL over a local CSV

```json
{"name": "duckdb_query", "arguments": {"sql": "SELECT county, count(*) AS n FROM read_csv_auto('/data/stations.csv') GROUP BY county", "allowed_dir": "/data", "max_rows": 100}}
```

## `duckdb_describe_file` — Describe a local CSV/Parquet/JSON file

```json
{"name": "duckdb_describe_file", "arguments": {"path": "/data/stations.csv", "allowed_dir": "/data", "preview_rows": 5}}
```

## `gov_service_write` — WRITE (confirm required; never auto-retry)

```json
{"name": "gov_service_write", "arguments": {"service": "dashboard", "method": "POST", "path": "/api/bookmarks", "body": {"name": "example"}, "confirm": true}}
```

## Notes

- `cwa_dataset` / `moenv_air_quality` need the operator's own API key in env (`CWA_API_KEY` / `MOENV_API_KEY`); without it they return an explicit error. Keys are never accepted as tool arguments.
- `gov_service_write`: show service/method/path/body to the user and get explicit confirmation before `confirm=true`; `GOV_MCP_READ_ONLY=1` disables it entirely.
- DuckDB tools are read-only, single SELECT/WITH, local files only; see API.md for the fail-closed rules.

## taiwan_procurement_check
Example: `{"category":"goods","amount_twd":6000000,"method":"open","gpa_annex":1,"gpa_subject_covered":true}` → tier + GPA verdict (screening aid, not legal advice; cannot_judge never means compliant).
