//! Unified collector schema `tw-collector/1` (AquaScope-style),
//! shared with taiwan-water-hub: every MCP tool result carries
//! `structuredContent.collector` with evidence / datum / unit /
//! quality fields, and every tool declares an `outputSchema`.
//!
//! Evidence kinds: `observed` 實測， `satellite` 衛星 (no satellite
//! source integrated yet — declared cannot_judge, never fabricated),
//! `model` 模型 (forecast/reanalysis/computed), `registry` 登錄/設計，
//! `statistics` 統計申報， `mixed` 混合證據， `local_file` 本機檔案
//! （來源未驗證）, `cannot_judge` 無法判讀 (never safe/normal).
//! Failed calls report `quality.status = "cannot_judge"` and
//! `evidence.kind = "cannot_judge"` (would-be kind in
//! `underlying_kind`): an error is never dressed up as data.
//!
//! Creator: HHHuang · License: MIT

use serde_json::{json, Value};

pub const SCHEMA: &str = "tw-collector/1";

fn evidence_label(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "observed" => ("實測", "Observed"),
        "satellite" => ("衛星", "Satellite"),
        "model" => ("模型", "Model"),
        "registry" => ("登錄/設計", "Registry/design"),
        "statistics" => ("統計申報", "Reported statistics"),
        "mixed" => ("混合證據", "Mixed evidence"),
        "local_file" => ("本機檔案（來源未驗證）", "Local file (provenance unverified)"),
        _ => ("無法判讀", "Cannot judge"),
    }
}

pub fn evidence_kinds() -> Value {
    json!([
        {"kind":"observed","label_zh":"實測","label_en":"Observed"},
        {"kind":"satellite","label_zh":"衛星","label_en":"Satellite",
         "meaning":"No satellite source is integrated yet; declared cannot_judge, never fabricated. / 目前未串接衛星來源，明示 cannot_judge，不假造。"},
        {"kind":"model","label_zh":"模型","label_en":"Model",
         "meaning":"Forecast/reanalysis/computed index; not an official observation or warning. / 預報、再分析或計算指標；非官方觀測或警戒。"},
        {"kind":"registry","label_zh":"登錄/設計","label_en":"Registry/design"},
        {"kind":"statistics","label_zh":"統計申報","label_en":"Reported statistics"},
        {"kind":"mixed","label_zh":"混合證據","label_en":"Mixed evidence",
         "meaning":"Read each record/section's own evidence fields. / 以各筆/各區塊自身標示為準。"},
        {"kind":"local_file","label_zh":"本機檔案（來源未驗證）","label_en":"Local file (provenance unverified)"},
        {"kind":"cannot_judge","label_zh":"無法判讀","label_en":"Cannot judge",
         "meaning":"Never means safe/normal/compliant. / 絕不代表安全/正常/合格。"},
    ])
}

/// (evidence, horizontal datum, vertical/reference datum, unit,
///  comparable across stations, quality flags) per tool.
fn tool_meta(name: &str, args: &Value) -> (&'static str, &'static str, &'static str, &'static str, bool, Vec<&'static str>) {
    match name {
        "water_level_dashboard" | "water_level_stations" | "water_level_warnings"
        | "water_data_river_level" | "wra_iow_river_stations" => (
            "observed",
            "EPSG:4326_as_published_crs_not_stated",
            "station_datum_mixed_relative_absolute",
            "m (varies by station: m/cm)",
            false,
            vec!["datum_mixed", "unit_varies_by_station", "not_directly_comparable",
                 "demo_thresholds_not_official_warning"],
        ),
        "groundwater_realtime" => (
            "observed",
            "EPSG:4326_as_published_crs_not_stated",
            "station_datum_mixed_relative_absolute",
            "m",
            false,
            vec!["datum_mixed", "not_directly_comparable"],
        ),
        "groundwater_wells" => (
            "registry", "EPSG:4326_as_published_crs_not_stated", "not_applicable",
            "not_applicable", false, vec!["well_registry_not_measurement"],
        ),
        "water_data_reservoirs" => (
            "observed", "EPSG:4326", "reservoir_level_datum_not_stated",
            "% (storage rate)", true, vec!["derived_ratio", "level_datum_not_stated"],
        ),
        "water_hub_catalog" | "water_hub_sources" | "water_hub_points" => (
            "mixed", "per_record_datum_field", "per_record_datum_field",
            "per_record_unit_meta_field", false,
            vec!["per_record_evidence_datum_unit_quality", "satellite_declared_cannot_judge"],
        ),
        "utility_outages" | "utility_address_check" => (
            "registry", "address_text_not_geocoded", "notice_period",
            "not_applicable", false, vec!["official_notices", "no_match_never_means_no_outage"],
        ),
        "bus_routes" | "bus_stops" | "bike_stations" => (
            "registry", "EPSG:4326_as_published_crs_not_stated", "not_applicable",
            "count/ETA as published", false, vec!["static_or_feed_registry"],
        ),
        "bus_nearby" | "bike_nearby" | "bus_realtime" | "bike_summary" => (
            "observed", "EPSG:4326_as_published_crs_not_stated", "not_applicable",
            "ETA minutes / vehicle count as published", false,
            vec!["realtime_feed_coverage_varies", "freshness_as_published"],
        ),
        "hillside_summary" | "hillside_debris" => (
            "registry", "EPSG:4326_as_published_crs_not_stated", "alert_rainfall_threshold",
            "mm (alert rainfall)", false, vec!["potential_stream_registry", "threshold_not_measurement"],
        ),
        "hillside_alerts" | "ncdr_alerts" => (
            "registry", "alert_area_as_published", "alert_period",
            "not_applicable", false, vec!["official_alerts", "no_alert_never_means_safe"],
        ),
        "dashboard_overview" | "dashboard_address" => (
            "mixed", "per_section", "per_section", "per_section", false,
            vec!["offline_sections_marked_not_fabricated"],
        ),
        "nlsc_town_village_at" => (
            "registry", "EPSG:4326_input", "not_applicable", "not_applicable",
            false, vec!["administrative_boundary_lookup"],
        ),
        "data_gov_tw_dataset" => (
            "registry", "dataset_metadata", "dataset_metadata", "dataset_metadata",
            false, vec!["metadata_not_data_values"],
        ),
        "cwa_dataset" => {
            let ds = args.get("dataset").and_then(|v| v.as_str()).unwrap_or("");
            if ds.starts_with("F-") {
                ("model", "EPSG:4326_as_published_crs_not_stated", "forecast_period",
                 "as published per element", false,
                 vec!["forecast_model_output", "not_observation"])
            } else {
                ("observed", "EPSG:4326_as_published_crs_not_stated", "station_datum_not_stated",
                 "as published per element", false, vec!["station_observation"])
            }
        }
        "moenv_air_quality" => (
            "observed", "EPSG:4326_as_published_crs_not_stated", "not_applicable",
            "AQI (dimensionless)", true, vec!["index_not_raw_concentration"],
        ),
        "duckdb_query" | "duckdb_describe_file" => (
            "local_file", "as_in_file_cannot_judge", "as_in_file_cannot_judge",
            "as_in_file_cannot_judge", false,
            vec!["provenance_unverified", "datum_unit_quality_must_be_checked_in_file"],
        ),
        "gov_services_catalog" | "gov_service_health" => (
            "registry", "not_applicable", "not_applicable", "not_applicable",
            false, vec!["local_service_registry"],
        ),
        "pmtiles_archive_info" => (
            "registry", "EPSG:3857_tile_grid_EPSG:4326_bounds", "not_applicable",
            "bytes/tiles as published", false,
            vec!["single_file_tile_archive_metadata", "archive_presence_not_data_freshness"],
        ),
        "gov_service_write" => (
            "registry", "not_applicable", "not_applicable", "not_applicable",
            false, vec!["write_requires_confirm_true"],
        ),
        // Generic GET to an unspecified endpoint: provenance is the
        // local service, but evidence/datum/unit cannot be judged
        // from the tool alone — say so instead of guessing.
        _ => (
            "cannot_judge", "cannot_judge", "cannot_judge", "cannot_judge",
            false, vec!["unspecified_endpoint", "check_record_fields_in_data"],
        ),
    }
}

pub fn collector_for(name: &str, args: &Value, is_error: bool, truncated: bool) -> Value {
    let (underlying, horizontal, vertical, unit, comparable, mut flags) = tool_meta(name, args);
    let kind = if is_error { "cannot_judge" } else { underlying };
    if is_error {
        flags.push("call_failed_no_data");
    }
    if truncated {
        flags.push("truncated_narrow_the_query");
    }
    flags.sort_unstable();
    flags.dedup();
    let (zh, en) = evidence_label(kind);
    let mut evidence = json!({"kind": kind, "label_zh": zh, "label_en": en});
    if underlying != kind {
        let (uzh, uen) = evidence_label(underlying);
        evidence["underlying_kind"] = json!(underlying);
        evidence["underlying_label_zh"] = json!(uzh);
        evidence["underlying_label_en"] = json!(uen);
    }
    json!({
        "schema": SCHEMA,
        "tool": name,
        "evidence": evidence,
        "datum": {"horizontal": horizontal, "vertical_or_reference": vertical},
        "unit": {"symbol": unit, "stated": !unit.contains("cannot_judge")},
        "quality": {
            "status": if is_error { "cannot_judge" } else if truncated || underlying == "cannot_judge" { "degraded" } else { "ok" },
            "flags": flags,
            "comparable_across_stations": comparable,
        },
        "note_zh": "證據/基準/單位/品質標示；cannot_judge 絕不代表安全/正常/合格，各筆資料以自身欄位為準。",
        "note_en": "Evidence/datum/unit/quality labels; cannot_judge never means safe/normal/compliant; per-record fields prevail.",
    })
}

/// Inject `collector` into a tool result (structuredContent + text).
pub fn annotate_result(name: &str, args: &Value, mut result: Value) -> Value {
    let is_error = result["isError"].as_bool().unwrap_or(false);
    let truncated = result["structuredContent"]["truncated"].as_bool().unwrap_or(false);
    let collector = collector_for(name, args, is_error, truncated);
    if result["structuredContent"].is_object() {
        result["structuredContent"]["collector"] = collector;
        // Keep the text content in sync unless it was truncated
        // (then the structured copy is intentionally partial).
        if !truncated {
            if let Ok(text) = serde_json::to_string_pretty(&result["structuredContent"]) {
                if text.chars().count() <= 60_000 {
                    result["content"] = json!([{"type": "text", "text": text}]);
                }
            }
        }
    }
    result
}

/// MCP outputSchema declared by every tool.
pub fn output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "source": {"type": "string"},
            "http_status": {"type": "integer"},
            "data": {"description": "Upstream payload as published. / 上游原始回傳。"},
            "error": {"type": "string"},
            "truncated": {"type": "boolean"},
            "collector": {
                "type": "object",
                "description": "Unified collector labels (tw-collector/1): evidence/datum/unit/quality. / 統一收集器標示：證據/基準/單位/品質。",
                "properties": {
                    "schema": {"type": "string", "const": SCHEMA},
                    "tool": {"type": "string"},
                    "evidence": {
                        "type": "object",
                        "properties": {
                            "kind": {"type": "string",
                                "enum": ["observed","satellite","model","registry","statistics","mixed","local_file","cannot_judge"]},
                            "label_zh": {"type": "string"},
                            "label_en": {"type": "string"},
                            "underlying_kind": {"type": "string"},
                        },
                        "required": ["kind","label_zh","label_en"],
                    },
                    "datum": {
                        "type": "object",
                        "properties": {
                            "horizontal": {"type": "string"},
                            "vertical_or_reference": {"type": "string"},
                        },
                        "required": ["horizontal","vertical_or_reference"],
                    },
                    "unit": {
                        "type": "object",
                        "properties": {
                            "symbol": {"type": "string"},
                            "stated": {"type": "boolean"},
                        },
                        "required": ["symbol","stated"],
                    },
                    "quality": {
                        "type": "object",
                        "properties": {
                            "status": {"type": "string", "enum": ["ok","degraded","cannot_judge"]},
                            "flags": {"type": "array", "items": {"type": "string"}},
                            "comparable_across_stations": {"type": "boolean"},
                        },
                        "required": ["status","flags","comparable_across_stations"],
                    },
                },
                "required": ["schema","tool","evidence","datum","unit","quality"],
            },
        },
        "required": ["collector"],
    })
}

pub fn schema_doc() -> Value {
    json!({
        "schema": SCHEMA,
        "evidence_kinds": evidence_kinds(),
        "quality_status": ["ok", "degraded", "cannot_judge"],
        "result_field": "structuredContent.collector {schema, tool, evidence{kind,label_zh,label_en,underlying_kind?}, datum{horizontal,vertical_or_reference}, unit{symbol,stated}, quality{status,flags,comparable_across_stations}}",
        "rules_zh": "呼叫失敗時 evidence.kind 與 quality.status 一律 cannot_judge（原種類保留在 underlying_kind）；水位/地下水各站基準（相對/絕對）與單位不一，comparable_across_stations=false，不可直接比較；衛星目前無來源、明示 cannot_judge 不假造；CWA 預報（F-*）標 model、測站（O-*）標 observed；DuckDB 本機檔案來源未驗證，datum/unit/quality 須查檔案本身；cannot_judge 絕不代表安全/正常/合格。",
        "rules_en": "Failed calls always report evidence.kind and quality.status as cannot_judge (would-be kind in underlying_kind); river/groundwater station datums (relative/absolute) and units vary, comparable_across_stations=false, values are not directly comparable; satellite has no integrated source and is declared cannot_judge, never fabricated; CWA forecasts (F-*) are model, station datasets (O-*) are observed; DuckDB local files have unverified provenance — check datum/unit/quality in the file itself; cannot_judge never means safe/normal/compliant.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_call_is_cannot_judge() {
        let c = collector_for("water_level_stations", &json!({}), true, false);
        assert_eq!(c["evidence"]["kind"], "cannot_judge");
        assert_eq!(c["evidence"]["underlying_kind"], "observed");
        assert_eq!(c["quality"]["status"], "cannot_judge");
        assert_eq!(c["quality"]["comparable_across_stations"], false);
    }

    #[test]
    fn cwa_forecast_is_model_station_is_observed() {
        let f = collector_for("cwa_dataset", &json!({"dataset":"F-C0032-001"}), false, false);
        assert_eq!(f["evidence"]["kind"], "model");
        let o = collector_for("cwa_dataset", &json!({"dataset":"O-A0001-001"}), false, false);
        assert_eq!(o["evidence"]["kind"], "observed");
    }

    #[test]
    fn annotate_injects_collector_and_syncs_text() {
        let r = annotate_result(
            "water_hub_points",
            &json!({}),
            json!({"content":[{"type":"text","text":"old"}],
                   "structuredContent":{"source":"x","data":{"a":1}},"isError":false}),
        );
        assert_eq!(r["structuredContent"]["collector"]["schema"], SCHEMA);
        assert!(r["content"][0]["text"].as_str().unwrap().contains("tw-collector/1"));
    }
}
