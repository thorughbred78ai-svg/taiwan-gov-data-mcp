# Unified collector / 統一收集器 — `tw-collector/1`

AquaScope-style unified collector contract shared by
taiwan-gov-data-mcp and taiwan-water-hub: every MCP tool result
carries evidence / datum / unit / quality labels, and every tool
declares an `outputSchema`.

統一收集器契約（與 taiwan-water-hub 共用）：每個 MCP 工具回傳
都帶證據/基準/單位/品質標示，每個工具都宣告 `outputSchema`。

## Where the labels live / 標示位置

- `structuredContent.collector` on **every** tool result
  (text content kept in sync unless truncated):

```json
{
  "schema": "tw-collector/1",
  "tool": "water_level_stations",
  "evidence": {"kind": "observed", "label_zh": "實測", "label_en": "Observed"},
  "datum": {"horizontal": "EPSG:4326_as_published_crs_not_stated",
            "vertical_or_reference": "station_datum_mixed_relative_absolute"},
  "unit": {"symbol": "m (varies by station: m/cm)", "stated": true},
  "quality": {"status": "ok",
              "flags": ["datum_mixed", "unit_varies_by_station",
                        "not_directly_comparable"],
              "comparable_across_stations": false}
}
```

- `outputSchema` in `tools/list` for all 37 tools.
- Resource `gov://collector-schema` returns the schema doc.
- `water_hub_catalog` / `water_hub_sources` / `water_hub_points`
  proxy taiwan-water-hub (127.0.0.1:8936) `/api/collector`,
  `/api/sources`, `/api/points`; each record there carries its
  own per-record evidence/datum/unit_meta/quality fields.

## Evidence kinds / 證據種類

| kind | 標示 | examples |
|---|---|---|
| `observed` | 實測 | river/groundwater levels, reservoir storage, AQI, realtime bus/bike, CWA station datasets (`O-*`) |
| `satellite` | 衛星 | **no satellite source integrated yet** — declared `cannot_judge` in the water-hub catalog, never fabricated |
| `model` | 模型 | CWA forecast datasets (`F-*`); ERA5 SPI via water-hub |
| `registry` | 登錄/設計 | outage notices, hillside potential streams, NCDR alerts, NLSC lookup, dataset metadata, service catalog |
| `statistics` | 統計申報 | annual aggregates via water-hub points |
| `mixed` | 混合證據 | dashboard aggregates, water-hub catalog/sources/points |
| `local_file` | 本機檔案（來源未驗證） | DuckDB query/describe over user files |
| `cannot_judge` | 無法判讀 | failed calls, unspecified generic GET; **never safe/normal/compliant** |

## Rules / 規則

- Failed call ⇒ `evidence.kind` and `quality.status` are
  `cannot_judge`; the would-be kind is kept in
  `evidence.underlying_kind`. An error is never dressed up as data.
  呼叫失敗 ⇒ 證據與品質一律 `cannot_judge`，原種類保留在
  `underlying_kind`。
- River/groundwater: station datums mix relative/absolute and
  units vary (m/cm), so `comparable_across_stations: false` —
  values are not directly comparable across stations.
  河川/地下水各站基準與單位不一，不可直接比較。
- CWA: forecast (`F-*`) is `model`, station data (`O-*`) is
  `observed` — decided from the actual `dataset` argument.
- DuckDB local files: provenance is unverified; datum/unit/
  quality must be checked in the file itself
  (`as_in_file_cannot_judge`).
  本機檔案來源未驗證，基準/單位/品質須查檔案本身。
- Generic `gov_service_get` to an unspecified endpoint cannot
  judge evidence/datum/unit from the tool alone and says so
  (`quality.status: degraded`, flag `unspecified_endpoint`);
  read the record fields in `data`.
- Truncated results carry flag `truncated_narrow_the_query` and
  `quality.status: degraded`.

Creator: HHHuang · License: MIT
