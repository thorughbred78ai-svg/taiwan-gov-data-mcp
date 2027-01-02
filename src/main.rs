//! taiwan-gov-data-mcp — 台灣政府開放資料 MCP Server（stdio JSON-RPC）
//! Creator: HHHuang · License: MIT
//!
//! 真正的 Model Context Protocol server：以 newline-delimited JSON-RPC 2.0
//! over stdio 提供 initialize / ping / tools/list / tools/call /
//! resources/list / resources/read / prompts/list / prompts/get。
//!
//! 工具整合三類來源：
//! 1. 本機姊妹套件 API（127.0.0.1，預設埠見 services()，可用環境變數覆寫）
//! 2. 中央機關公開 API（NCDR、水利署 IoW、國土測繪中心 NLSC、
//!    政府資料開放平臺 data.gov.tw；CWA / 環境部需使用者自備金鑰環境變數）
//! 3. 本機 DuckDB 唯讀 SQL（v1.1.0，bundled、in-memory）：SELECT/WITH
//!    白名單查詢本機 CSV/Parquet/JSON，路徑限制與參數化見 duckdb_sql.rs
//!
//! 統一收集器（tw-collector/1，src/collector.rs）：每個工具回傳
//! structuredContent.collector 證據（實測/衛星/模型/登錄/統計/
//! 混合/無法判讀）/datum/unit/quality 欄位並宣告 outputSchema；
//! 衛星目前無來源，明示 cannot_judge 不假造。water_hub_* 工具
//! 直連 taiwan-water-hub（8936）統一收集器目錄/來源/點位。
//!
//! 唯讀優先：41 個工具中 38 個唯讀（annotations.readOnlyHint=true）；
//! 寫入工具 gov_service_write 與 AI 閘門 ai_start/ai_stop 標示 readOnlyHint=false，
//! 且呼叫時必須帶 confirm=true，否則不送出任何請求。
//! GOV_MCP_READ_ONLY=1 可完全停用寫入。
//!
//! HTTP 以系統 curl 子程序執行（與姊妹套件一致）；URL 與含金鑰的 header
//! 寫入權限 600 的暫存 curl 設定檔，不出現在命令列（ps 看不到金鑰）。
//! 本程式不儲存任何金鑰、不綁任何網路埠（stdio only）。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

mod ai_feature;
mod ai_status;
mod collector;
mod duckdb_sql;

use serde_json::{json, Map, Value};
use std::io::{BufRead, Read, Write};
use std::process::{Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");
static AI_GATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
fn ai_gate() -> bool {
    // AI_ENABLED=0 starts with the gate off (checked once per call is
    // harmless: start/stop tools flip AI_GATE for this process only).
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        if std::env::var("AI_ENABLED").map(|v| v.trim() == "0").unwrap_or(false) {
            AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
        }
    });
    AI_GATE.load(std::sync::atomic::Ordering::Relaxed)
}
const MAX_TEXT_CHARS: usize = 60_000;
const SUPPORTED_PROTOCOLS: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

// ---------------------------------------------------------------------------
// 本機服務註冊表 / Local service registry
// ---------------------------------------------------------------------------

struct Service {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    port: u16,
    health_path: &'static str,
}

fn services() -> Vec<Service> {
    vec![
        Service { id: "water_data", name_zh: "台灣水資源資料", name_en: "Taiwan Water Data", port: 8901, health_path: "/api/health" },
        Service { id: "water_quality", name_zh: "台灣水質指標", name_en: "Taiwan Water Quality", port: 8903, health_path: "/health" },
        Service { id: "water_use", name_zh: "台灣用水統計", name_en: "Taiwan Water Use", port: 8906, health_path: "/api/health" },
        Service { id: "flood_impact", name_zh: "台灣淹水影響", name_en: "Taiwan Flood Impact", port: 8907, health_path: "/api/health" },
        Service { id: "groundwater", name_zh: "台灣地下水", name_en: "Taiwan Groundwater", port: 8908, health_path: "/api/health" },
        Service { id: "road_safety", name_zh: "台灣道路安全", name_en: "Taiwan Road Safety", port: 8914, health_path: "/api/health" },
        Service { id: "sewer_connection", name_zh: "台灣污水接管", name_en: "Taiwan Sewer Connection", port: 8915, health_path: "/api/health" },
        Service { id: "water_level", name_zh: "台灣水位警戒/淹水感測", name_en: "Taiwan Water-Level Alert", port: 8917, health_path: "/api/health" },
        Service { id: "utility_outage", name_zh: "台灣停水停電查詢", name_en: "Taiwan Utility Outage", port: 8920, health_path: "/api/health" },
        Service { id: "bus", name_zh: "台灣公車資訊", name_en: "Taiwan Bus Info", port: 8921, health_path: "/api/health" },
        Service { id: "bike", name_zh: "台灣公共自行車", name_en: "Taiwan Bike Info", port: 8922, health_path: "/api/health" },
        Service { id: "hillside", name_zh: "台灣山坡地保育/土石流", name_en: "Taiwan Hillside Conservation", port: 8923, health_path: "/api/health" },
        Service { id: "dashboard", name_zh: "台灣開放資料儀表板", name_en: "Taiwan Open Dashboard", port: 8925, health_path: "/api/health" },
        Service { id: "procurement_radar", name_zh: "台灣政府採購雷達/採購法檢核", name_en: "Taiwan Procurement Radar / Act check", port: 8930, health_path: "/healthz" },
        Service { id: "water_hub", name_zh: "台灣統一水資源圖台（統一收集器）", name_en: "Taiwan Water Hub (unified collector)", port: 8936, health_path: "/api/health" },
    ]
}

fn find_service(id: &str) -> Option<Service> {
    services().into_iter().find(|s| s.id == id)
}

/// 服務 base URL：環境變數 GOV_MCP_URL_<ID大寫> 覆寫，預設 http://127.0.0.1:<port>。
/// 安全預設：覆寫值只接受 localhost，除非 GOV_MCP_ALLOW_REMOTE=1（防 SSRF 誤用）。
fn base_url(svc: &Service) -> Result<String, String> {
    let key = format!("GOV_MCP_URL_{}", svc.id.to_uppercase());
    if let Ok(v) = std::env::var(&key) {
        let v = v.trim().trim_end_matches('/').to_string();
        if v.is_empty() {
            return Err(format!("{key} is empty"));
        }
        let local = v.starts_with("http://127.0.0.1")
            || v.starts_with("http://localhost")
            || v.starts_with("http://[::1]");
        if !local && std::env::var("GOV_MCP_ALLOW_REMOTE").as_deref() != Ok("1") {
            return Err(format!(
                "{key}={v} is not localhost; refusing (set GOV_MCP_ALLOW_REMOTE=1 to allow remote service URLs)"
            ));
        }
        return Ok(v);
    }
    Ok(format!("http://127.0.0.1:{}", svc.port))
}

// ---------------------------------------------------------------------------
// 小工具 / Helpers
// ---------------------------------------------------------------------------

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn build_url(base: &str, path: &str, pairs: &[(String, String)]) -> String {
    let mut url = format!("{base}{path}");
    let pairs: Vec<&(String, String)> = pairs.iter().filter(|(_, v)| !v.is_empty()).collect();
    if !pairs.is_empty() {
        url.push('?');
        url.push_str(
            &pairs
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect::<Vec<_>>()
                .join("&"),
        );
    }
    url
}

fn arg_str(args: &Value, key: &str) -> String {
    match args.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn arg_limit(args: &Value, default: i64, max: i64) -> i64 {
    let v = args
        .get("limit")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(default);
    v.clamp(1, max)
}

fn arg_f64(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(|v| {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    })
}

fn pairs_from(args: &Value, keys: &[&str]) -> Vec<(String, String)> {
    keys.iter()
        .map(|k| (k.to_string(), arg_str(args, k)))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

fn timeout_secs() -> u64 {
    std::env::var("GOV_MCP_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30)
        .clamp(5, 120)
}

/// 以 curl 抓取。URL/headers 寫入 600 暫存設定檔，避免金鑰出現在命令列。
fn fetch(
    method: &str,
    url: &str,
    body: Option<&str>,
    headers: &[(String, String)],
) -> Result<(u16, String), String> {
    let cfg_path = std::env::temp_dir().join(format!(
        "taiwan-gov-data-mcp-{}-{}.curlcfg",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut cfg = format!("url = \"{}\"\n", esc(url));
    for (k, v) in headers {
        cfg.push_str(&format!("header = \"{}: {}\"\n", esc(k), esc(v)));
    }
    {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts
            .open(&cfg_path)
            .map_err(|e| format!("cannot create curl config: {e}"))?;
        f.write_all(cfg.as_bytes())
            .map_err(|e| format!("cannot write curl config: {e}"))?;
    }
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "--max-time",
        &timeout_secs().to_string(),
        "--max-filesize",
        "20000000",
        "-A",
        concat!("taiwan-gov-data-mcp/", env!("CARGO_PKG_VERSION")),
        "-H",
        "Accept: application/json, text/xml, */*",
        "-w",
        "\n__GOV_MCP_STATUS__:%{http_code}",
        "-K",
    ])
    .arg(&cfg_path);
    if method != "GET" {
        cmd.args(["-X", method]);
    }
    if body.is_some() {
        cmd.args(["-H", "Content-Type: application/json", "--data-binary", "@-"]);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        let _ = std::fs::remove_file(&cfg_path);
        format!("cannot run curl (is curl installed?): {e}")
    })?;
    if let Some(b) = body {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b.as_bytes());
        }
    }
    let out = child.wait_with_output();
    let _ = std::fs::remove_file(&cfg_path);
    let out = out.map_err(|e| format!("curl failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if let Some(idx) = stdout.rfind("\n__GOV_MCP_STATUS__:") {
        let (body_text, status_text) = stdout.split_at(idx);
        let status: u16 = status_text
            .trim_start_matches("\n__GOV_MCP_STATUS__:")
            .trim()
            .parse()
            .unwrap_or(0);
        if status == 0 {
            return Err(format!("request failed: {stderr}"));
        }
        return Ok((status, body_text.to_string()));
    }
    Err(format!(
        "request failed (curl exit {:?}): {}",
        out.status.code(),
        if stderr.is_empty() { stdout } else { stderr }
    ))
}

fn truncate_chars(s: &str, max: usize) -> (String, bool) {
    if s.chars().count() <= max {
        return (s.to_string(), false);
    }
    let cut: String = s.chars().take(max).collect();
    (cut, true)
}

/// MCP tool result：text content + structuredContent（未截斷時）。
fn tool_result(source: &str, http_status: u16, body: &str) -> Value {
    let parsed: Value = serde_json::from_str(body).unwrap_or_else(|_| json!(body));
    let wrapper = json!({
        "source": source,
        "http_status": http_status,
        "data": parsed,
    });
    let text = serde_json::to_string_pretty(&wrapper).unwrap_or_else(|_| body.to_string());
    let (text, truncated) = truncate_chars(&text, MAX_TEXT_CHARS);
    let text = if truncated {
        format!("{text}\n...[truncated at {MAX_TEXT_CHARS} chars; narrow the query with county/q/limit]")
    } else {
        text
    };
    let structured = if truncated {
        json!({"source": source, "http_status": http_status, "truncated": true})
    } else {
        wrapper
    };
    json!({
        "content": [{"type": "text", "text": text}],
        "structuredContent": structured,
        "isError": http_status >= 400,
    })
}

fn tool_error(message: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": message}],
        "structuredContent": {"error": message},
        "isError": true,
    })
}

/// DuckDB 等本機計算工具的回傳：structuredContent{source,data}。
fn local_tool_result(source: &str, result: Result<Value, String>) -> Value {
    match result {
        Ok(data) => {
            let wrapper = json!({"source": source, "data": data});
            let text = serde_json::to_string_pretty(&wrapper).unwrap_or_default();
            let (text, truncated) = truncate_chars(&text, MAX_TEXT_CHARS);
            let text = if truncated {
                format!("{text}\n...[truncated at {MAX_TEXT_CHARS} chars; narrow the query / 請縮小查詢]")
            } else {
                text
            };
            json!({
                "content": [{"type": "text", "text": text}],
                "structuredContent": if truncated {
                    json!({"source": source, "truncated": true})
                } else {
                    wrapper
                },
                "isError": false,
            })
        }
        Err(e) => tool_error(&e),
    }
}

fn local_get(service_id: &str, path: &str, pairs: Vec<(String, String)>) -> Value {
    let svc = match find_service(service_id) {
        Some(s) => s,
        None => return tool_error(&format!("unknown service id: {service_id}")),
    };
    let base = match base_url(&svc) {
        Ok(b) => b,
        Err(e) => return tool_error(&e),
    };
    let url = build_url(&base, path, &pairs);
    match fetch("GET", &url, None, &[]) {
        Ok((status, body)) => tool_result(&format!("{} {url}", svc.id), status, &body),
        Err(e) => tool_error(&format!(
            "{} ({}) unreachable at {url}: {e}. Is the local service running (or socket-activated)? Do not fabricate data. 本機服務未啟動時請先啟動該套件，不要假造資料。",
            svc.name_zh, svc.id
        )),
    }
}

fn central_get(source: &str, url: &str, headers: &[(String, String)]) -> Value {
    match fetch("GET", url, None, headers) {
        Ok((status, body)) => tool_result(source, status, &body),
        Err(e) => tool_error(&format!("{source} request failed: {e}")),
    }
}

// ---------------------------------------------------------------------------
// 中央機關公開 API / Central-agency public APIs
// ---------------------------------------------------------------------------

fn xml_tag(block: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    if let Some(start) = block.find(&open) {
        if let Some(gt) = block[start..].find('>') {
            let rest = &block[start + gt + 1..];
            let close = format!("</{tag}>");
            if let Some(end) = rest.find(&close) {
                return decode_entities(&strip_tags(&rest[..end])).trim().to_string();
            }
        }
    }
    String::new()
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

/// NCDR 即時防災警戒 Atom feed（免金鑰，2026-12-26 實測 200）。
fn ncdr_alerts(args: &Value) -> Value {
    let q = arg_str(args, "q");
    let limit = arg_limit(args, 20, 200) as usize;
    let url = "https://alerts.ncdr.nat.gov.tw/RssAtomFeed.ashx";
    let (status, body) = match fetch("GET", url, None, &[]) {
        Ok(v) => v,
        Err(e) => return tool_error(&format!("NCDR request failed: {e}")),
    };
    if status >= 400 {
        return tool_result("NCDR alerts.ncdr.nat.gov.tw", status, &body);
    }
    let mut alerts = Vec::new();
    let mut total = 0usize;
    for entry in body.split("<entry>").skip(1) {
        let title = xml_tag(entry, "title");
        let summary = xml_tag(entry, "summary");
        if !q.is_empty() && !title.contains(&q) && !summary.contains(&q) {
            continue;
        }
        total += 1;
        if alerts.len() < limit {
            let link = entry
                .split("href=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("")
                .to_string();
            alerts.push(json!({
                "title": title,
                "summary": summary,
                "updated": xml_tag(entry, "updated"),
                "id": xml_tag(entry, "id"),
                "link": decode_entities(&link),
            }));
        }
    }
    let out = json!({
        "source": "國家災害防救科技中心 NCDR 即時防災警戒 (alerts.ncdr.nat.gov.tw)",
        "total_matched": total,
        "returned": alerts.len(),
        "alerts": alerts,
        "note_zh": "警戒以主管機關最新公告為準；查無符合不代表安全。",
        "note_en": "Follow the latest official announcements; no match does not mean safe.",
    });
    tool_result("NCDR", 200, &out.to_string())
}

/// 水利署 IoW 河川/區排水位站（免金鑰，2026-12-26 實測 200、1,712 站）。
fn wra_iow_stations(args: &Value) -> Value {
    let county = arg_str(args, "county");
    let q = arg_str(args, "q");
    let limit = arg_limit(args, 50, 500) as usize;
    let url = "https://iot.wra.gov.tw/river/stations";
    let (status, body) = match fetch("GET", url, None, &[]) {
        Ok(v) => v,
        Err(e) => return tool_error(&format!("WRA IoW request failed: {e}")),
    };
    if status >= 400 {
        return tool_result("WRA IoW iot.wra.gov.tw", status, &body);
    }
    let arr: Vec<Value> = serde_json::from_str(&body).unwrap_or_default();
    let mut rows = Vec::new();
    let mut total = 0usize;
    for st in &arr {
        let county_name = st["CountyName"].as_str().unwrap_or("");
        let name = st["Name"].as_str().unwrap_or("");
        let town = st["TownName"].as_str().unwrap_or("");
        let basin = st["BasinName"].as_str().unwrap_or("");
        if !county.is_empty() && !county_name.contains(&county) {
            continue;
        }
        if !q.is_empty() && !name.contains(&q) && !town.contains(&q) && !basin.contains(&q) {
            continue;
        }
        total += 1;
        if rows.len() < limit {
            let measurements: Vec<Value> = st["Measurements"]
                .as_array()
                .map(|ms| {
                    ms.iter()
                        .map(|m| {
                            json!({
                                "name": m["Name"], "value": m["Value"],
                                "unit": m["SIUnit"], "timestamp": m["TimeStamp"],
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            rows.push(json!({
                "station_id": st["StationId"],
                "name": name,
                "county": county_name,
                "town": town,
                "basin": basin,
                "lat": st["Latitude"],
                "lon": st["Longtiude"],
                "admin": st["AdminName"],
                "measurements": measurements,
            }));
        }
    }
    let out = json!({
        "source": "經濟部水利署水資源物聯網 IoW (iot.wra.gov.tw/river/stations)",
        "total_stations_upstream": arr.len(),
        "total_matched": total,
        "returned": rows.len(),
        "stations": rows,
        "note_zh": "上游不含警戒水位；測值混有相對水深與絕對高程基準，判讀請用 water_level_stations（無法判讀不代表安全）。",
        "note_en": "Upstream has no alert thresholds and mixes relative/absolute datums; use water_level_stations for graded judgement (unknown is not safe).",
    });
    tool_result("WRA IoW", 200, &out.to_string())
}

/// 國土測繪中心 NLSC 座標查鄉鎮市區/村里（免金鑰，2026-12-26 實測 200）。
fn nlsc_town_village(args: &Value) -> Value {
    let (lon, lat) = match (arg_f64(args, "lon"), arg_f64(args, "lat")) {
        (Some(lon), Some(lat)) if (118.0..=123.0).contains(&lon) && (21.0..=27.0).contains(&lat) => {
            (lon, lat)
        }
        _ => {
            return tool_error(
                "lon/lat required and must be within Taiwan range (lon 118-123, lat 21-27)",
            )
        }
    };
    let url = format!("https://api.nlsc.gov.tw/other/TownVillagePointQuery/{lon}/{lat}");
    let (status, body) = match fetch("GET", &url, None, &[]) {
        Ok(v) => v,
        Err(e) => return tool_error(&format!("NLSC request failed: {e}")),
    };
    if status >= 400 {
        return tool_result("NLSC api.nlsc.gov.tw", status, &body);
    }
    let out = json!({
        "source": "內政部國土測繪中心 NLSC TownVillagePointQuery (api.nlsc.gov.tw)",
        "lon": lon, "lat": lat,
        "county_code": xml_tag(&body, "ctyCode"),
        "county": xml_tag(&body, "ctyName"),
        "town_code": xml_tag(&body, "townCode"),
        "town": xml_tag(&body, "townName"),
        "village_code": xml_tag(&body, "villageCode"),
        "village": xml_tag(&body, "villageName"),
    });
    tool_result("NLSC", 200, &out.to_string())
}

/// 政府資料開放平臺 data.gov.tw 資料集詮釋資料（免金鑰 GET，2026-12-26 實測 dataset/6564 200）。
fn data_gov_tw_dataset(args: &Value) -> Value {
    let id = arg_str(args, "dataset_id");
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return tool_error("dataset_id must be a numeric data.gov.tw dataset id, e.g. 6564");
    }
    let url = format!("https://data.gov.tw/api/v2/rest/dataset/{id}");
    central_get("data.gov.tw 政府資料開放平臺", &url, &[])
}

/// 中央氣象署 CWA 開放資料（需使用者自備 CWA_API_KEY 環境變數；無金鑰實測 401）。
fn cwa_dataset(args: &Value) -> Value {
    let dataset = arg_str(args, "dataset");
    const ALLOWED: [&str; 3] = ["F-C0032-001", "O-A0001-001", "O-A0002-001"];
    if !ALLOWED.contains(&dataset.as_str()) {
        return tool_error(&format!(
            "dataset must be one of {ALLOWED:?} (F-C0032-001 一般天氣預報 / O-A0001-001 自動氣象站 / O-A0002-001 自動雨量站)"
        ));
    }
    let key = match std::env::var("CWA_API_KEY") {
        Ok(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => {
            return tool_error(
                "CWA_API_KEY environment variable is not set. Apply for a free key at https://opendata.cwa.gov.tw/ and set it in the MCP host env config; this server never stores keys. 未設定 CWA_API_KEY，請至氣象署開放資料平臺申請後放入 MCP host 環境變數。",
            )
        }
    };
    let mut pairs = vec![
        ("format".to_string(), "JSON".to_string()),
        ("limit".to_string(), arg_limit(args, 10, 100).to_string()),
    ];
    let loc = arg_str(args, "location_name");
    if !loc.is_empty() {
        pairs.push(("locationName".to_string(), loc));
    }
    let url = build_url(
        "https://opendata.cwa.gov.tw",
        &format!("/api/v1/rest/datastore/{dataset}"),
        &pairs,
    );
    // 金鑰走 Authorization header（經 600 curl 設定檔），不出現在命令列/URL。
    central_get(
        "CWA 中央氣象署 opendata.cwa.gov.tw",
        &url,
        &[("Authorization".to_string(), key)],
    )
}

/// 環境部 MOENV 空氣品質 AQI（需使用者自備 MOENV_API_KEY；無金鑰實測回「api_key 不存在」）。
fn moenv_air_quality(args: &Value) -> Value {
    let key = match std::env::var("MOENV_API_KEY") {
        Ok(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => {
            return tool_error(
                "MOENV_API_KEY environment variable is not set. Apply at https://data.moenv.gov.tw/ and set it in the MCP host env config; this server never stores keys. 未設定 MOENV_API_KEY，請至環境部環境資料開放平臺申請。",
            )
        }
    };
    let mut pairs = vec![
        ("api_key".to_string(), key),
        ("limit".to_string(), arg_limit(args, 20, 200).to_string()),
        ("format".to_string(), "JSON".to_string()),
    ];
    let county = arg_str(args, "county");
    if !county.is_empty() {
        pairs.push(("filters".to_string(), format!("county,EQ,{county}")));
    }
    let url = build_url("https://data.moenv.gov.tw", "/api/v2/aqx_p_432", &pairs);
    // api_key 在 URL 內，但 URL 只寫入 600 curl 設定檔，不出現在命令列。
    central_get("MOENV 環境部 data.moenv.gov.tw aqx_p_432", &url, &[])
}

// ---------------------------------------------------------------------------
// 工具定義 / Tool definitions
// ---------------------------------------------------------------------------

fn prop(ty: &str, desc: &str) -> Value {
    json!({"type": ty, "description": desc})
}

fn schema(props: Vec<(&str, Value)>, required: &[&str]) -> Value {
    let mut map = Map::new();
    for (k, v) in props {
        map.insert(k.to_string(), v);
    }
    json!({
        "type": "object",
        "properties": map,
        "required": required,
        "additionalProperties": false,
    })
}

fn service_enum_prop() -> Value {
    let ids: Vec<&str> = services().iter().map(|s| s.id).collect();
    json!({
        "type": "string",
        "enum": ids,
        "description": "本機服務 id / local service id (see gov_services_catalog)",
    })
}

fn tool(name: &str, title: &str, desc: &str, input: Value, read_only: bool, open_world: bool) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": desc,
        "inputSchema": input,
        "outputSchema": collector::output_schema(),
        "annotations": {
            "title": title,
            "readOnlyHint": read_only,
            "destructiveHint": !read_only,
            "idempotentHint": read_only,
            "openWorldHint": open_world,
        },
    })
}

fn limit_prop(default: i64, max: i64) -> Value {
    json!({"type": "integer", "minimum": 1, "maximum": max, "default": default,
           "description": "回傳筆數上限 / max rows returned"})
}


// ---- Six-language main copy (batch1 2026-12-31) ----
// GOV_MCP_LANG=zh-TW|en|ja|ko|fr|de (or --lang <code>) selects the
// initialize instructions + --help headline. Partial by design: tool
// descriptions remain zh-TW/en and are labelled as such; cannot_judge
// semantics are identical in every language.
fn ui_lang() -> String {
    let raw = std::env::var("GOV_MCP_LANG").unwrap_or_default();
    match raw.trim().to_lowercase().as_str() {
        "ja" => "ja".into(),
        "ko" => "ko".into(),
        "fr" => "fr".into(),
        "de" => "de".into(),
        "en" => "en".into(),
        _ => "zh".into(),
    }
}

fn instructions_for(lang: &str) -> &'static str {
    match lang {
        "ja" => "台湾政府オープンデータ MCP：ローカル水資源／生活系パッケージ API と中央機関の公開 API を統合。DuckDB 読み取り専用 SQL ツール付き。書き込みツールは gov_service_write のみで、ユーザーの明示的確認と confirm=true が必須。判定不能／該当なしは安全を意味しません。サービス停止時はエラーを返し、データを捏造しません。PMTiles: pmtiles_archive_info で旗艦サービスの単一ファイルアーカイブを確認できます。ツール説明は繁体字中国語／英語のみ（部分翻訳）。",
        "ko" => "대만 정부 오픈데이터 MCP: 로컬 수자원/생활 패키지 API와 중앙 기관 공개 API를 통합합니다. DuckDB 읽기 전용 SQL 도구 포함. 쓰기 도구는 gov_service_write뿐이며 사용자의 명시적 확인과 confirm=true가 필요합니다. 판단 불가/해당 없음은 안전을 의미하지 않습니다. 서비스가 오프라인이면 오류를 반환하고 데이터를 지어내지 않습니다. PMTiles: pmtiles_archive_info로 플래그십 서비스의 단일 파일 아카이브를 확인할 수 있습니다. 도구 설명은 번체 중국어/영어만 제공됩니다(부분 번역).",
        "fr" => "MCP des données ouvertes du gouvernement de Taïwan : API locales eau/vie quotidienne et API publiques centrales, plus SQL DuckDB en lecture seule. Seul outil d'écriture : gov_service_write, avec confirmation explicite de l'utilisateur et confirm=true. Indéterminable / aucun résultat ne signifie pas sûr. Service hors ligne = erreur, jamais de données inventées. PMTiles : pmtiles_archive_info vérifie les archives monofichier des services phares. Descriptions d'outils en chinois traditionnel / anglais uniquement (traduction partielle).",
        "de" => "MCP für offene Regierungsdaten Taiwans: lokale Wasser-/Alltags-APIs und öffentliche APIs der Zentralbehörden, plus DuckDB-SQL nur lesend. Einziges Schreibwerkzeug: gov_service_write, nur mit ausdrücklicher Nutzerbestätigung und confirm=true. Nicht beurteilbar / kein Treffer bedeutet nicht sicher. Offline-Dienste liefern Fehler, nie erfundene Daten. PMTiles: pmtiles_archive_info prüft Einzeldatei-Archive der Flaggschiff-Dienste. Werkzeugbeschreibungen nur in traditionellem Chinesisch / Englisch (Teilübersetzung).",
        "en" => "Taiwan government open-data MCP: local water/livelihood package APIs plus central-agency public APIs, and read-only DuckDB SQL tools. The single write tool gov_service_write requires explicit user confirmation and confirm=true. cannot_judge / no match never means safe. Offline services return errors, never fabricated data. PMTiles: pmtiles_archive_info checks flagship single-file archives. Tool descriptions are zh-TW/en (partial translation).",
        _ => "台灣政府開放資料 MCP：整合本機水資源/民生套件 API 與中央機關公開 API，另有 DuckDB 唯讀 SQL 工具。唯一寫入工具 gov_service_write 必須先取得使用者確認並帶 confirm=true。無法判讀/查無不代表安全；服務離線回錯誤、不假造。PMTiles：pmtiles_archive_info 可查旗艦服務單檔封存。工具說明為繁體中文／英文（部分翻譯）。",
    }
}

// ---- PMTiles (batch1 2026-12-31) ----
fn pmtiles_archive_info(args: &Value) -> Value {
    let service = arg_str(args, "service");
    let collection = arg_str(args, "collection");
    let (port, default_collection) = match service.as_str() {
        "geosecure" => (8937u16, "demo-stations"),
        "water_hub" => (8936, "reservoir"),
        "gis_ai" => (8931, ""),
        _ => return tool_error("service must be geosecure|water_hub|gis_ai; cannot_judge"),
    };
    let collection = if collection.is_empty() { default_collection.to_string() } else { collection };
    if collection.is_empty()
        || !collection.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
    {
        return tool_error("collection id required ([A-Za-z0-9_-]+); cannot_judge");
    }
    let max_zoom = args.get("max_zoom").and_then(|v| v.as_i64()).unwrap_or(10).clamp(0, 14);
    let url = format!("http://127.0.0.1:{port}/pmtiles/{collection}.pmtiles?max_zoom={max_zoom}");
    // Range-probe the 127-byte header; never download the whole archive.
    match fetch("GET", &url, None, &[("Range".into(), "bytes=0-126".into())]) {
        Ok((status, body)) => {
            let magic_ok = body.starts_with("PMTiles");
            tool_result("pmtiles_archive_info", status, &json!({
                "service": service, "collection": collection, "url": url,
                "format": "PMTiles v3 (MVT)", "header_magic_ok": magic_ok,
                "judgeable": magic_ok && (status == 200 || status == 206),
                "status": if magic_ok { "ok" } else { "cannot_judge" },
                "note": "Download or stream with Range requests (pmtiles.js/MapLibre). \
                         Features without geometry are excluded upstream, never guessed; \
                         cannot_judge never means safe/empty.",
                "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
            }).to_string())
        }
        Err(e) => tool_result("pmtiles_archive_info", 0, &json!({
            "service": service, "collection": collection, "url": url,
            "judgeable": false, "status": "cannot_judge",
            "error": e,
            "note": "Service unreachable or archive not judgeable; not empty/safe.",
        }).to_string()),
    }
}

fn tools_list() -> Vec<Value> {
    let county = || prop("string", "縣市名，如 桃園市 / county name, e.g. 桃園市");
    let q = || prop("string", "關鍵字 / keyword");
    vec![
        tool("ai_status", "本機 AI 狀態 / Local AI status",
            "AI 閘門、Ollama 可達性（TCP 探測不推論）、系統負載分級與自動參數（模型/並行/timeout/雲端升級）、雲端是否已設定（不回傳金鑰）。Local AI gate, Ollama reachability (TCP probe, no inference), load tier and auto-adapted parameters; cloud configured or not (key never returned). Read-only.",
            schema(vec![], &[]), true, false),
        tool("ai_task", "本機 AI 任務 / Local AI task",
            "摘要/分類/問答/異常偵測/報告草稿：本機 Ollama qwen 優先，信心<0.80或複雜才升級雲端，機密/個資永不升級，無雲端金鑰回 cannot_judge 不假造，高風險須人工確認，負載過高延後。Summary/classify/QA/anomaly/report-draft via local Ollama qwen first; cloud only on low confidence/complex and never for confidential data; no cloud key = cannot_judge; high risk needs human confirmation. Read-only (advisory draft only).",
            schema(vec![
                ("task", prop("string", "summary|classify|qa|anomaly|report_draft")),
                ("text", prop("string", "輸入文字（<=8000字）/ input text (<=8000 chars)")),
                ("question", prop("string", "qa 任務的問題 / question for qa")),
                ("sensitivity", prop("string", "public|internal|confidential|personal_data（不明視為機密）")),
                ("risk", prop("string", "low|medium|high|critical")),
                ("complex", prop("boolean", "複雜任務（可升級雲端，非機密時）/ complex task")),
                ("human_confirmed", prop("boolean", "高風險已人工確認 / high risk human-confirmed")),
            ], &["task", "text"]), true, false),
        tool("ai_start", "啟動 AI 閘門 / Start AI gate",
            "僅啟動本 MCP 程序的 AI 功能閘門，不啟停共用 Ollama。Enable this process's AI gate only; shared Ollama untouched.",
            schema(vec![], &[]), false, false),
        tool("ai_stop", "停止 AI 閘門 / Stop AI gate",
            "僅停止本 MCP 程序的 AI 功能閘門，不啟停共用 Ollama。Disable this process's AI gate only; shared Ollama untouched.",
            schema(vec![], &[]), false, false),
        tool("gov_services_catalog", "本機服務目錄 / Local services catalog",
            "列出本 MCP 整合的本機姊妹套件（id/名稱/預設埠/health 路徑/覆寫環境變數），可選即時健康探測。List integrated local sister packages; optionally probe health live. Read-only.",
            schema(vec![("probe_health", prop("boolean", "是否即時探測每個服務 health（預設 false）/ probe each health endpoint"))], &[]),
            true, false),
        tool("gov_service_health", "服務健康檢查 / Service health",
            "查單一本機服務 health。Check one local service's health endpoint. Read-only.",
            schema(vec![("service", service_enum_prop())], &["service"]), true, false),
        tool("gov_service_get", "通用唯讀 GET / Generic read-only GET",
            "對任一本機服務的 /api/* 路徑做唯讀 GET（路徑白名單驗證、query 物件參數）。Generic read-only GET to any local service /api/* path. Read-only; prefer the specific tools below when available.",
            schema(vec![
                ("service", service_enum_prop()),
                ("path", prop("string", "路徑，如 /api/dashboard（須以 /api/ 開頭）/ path starting with /api/")),
                ("query", json!({"type": "object", "description": "query 參數物件（值為字串/數字/布林）/ query params object", "additionalProperties": {"type": ["string", "number", "boolean"]}})),
            ], &["service", "path"]), true, false),
        tool("water_level_dashboard", "水位警戒儀表板 / Water-level dashboard",
            "台灣水位警戒彙總（8917）：各等級站數、縣市彙總、最接近警戒站。示範門檻非官方警戒，無法判讀不代表安全。Water-level alert summary; demo thresholds are not official warnings, unknown is not safe. Read-only.",
            schema(vec![], &[]), true, false),
        tool("water_level_stations", "水位測站分級 / Water-level stations",
            "河川/區排水位站清單與警戒分級（8917）。level: normal|watch|warning|danger|unknown。Stations with graded levels. Read-only.",
            schema(vec![("county", county()), ("level", prop("string", "normal|watch|warning|danger|unknown")), ("q", q()), ("limit", limit_prop(100, 1000))], &[]),
            true, false),
        tool("water_level_warnings", "水位警戒清單 / Water-level warnings",
            "注意等級以上水位站（8917）。Stations at watch level or above. Read-only.",
            schema(vec![("county", county()), ("limit", limit_prop(100, 1000))], &[]), true, false),
        tool("utility_outages", "停水停電公告 / Utility outages",
            "停水/降壓/計畫性停電公告（8920）。kind: water|power；provider: taiwater|taipei_water|taipower；status: ongoing|upcoming|ended|unknown。查無不代表無停水停電。Outage notices; no match does not mean no outage. Read-only.",
            schema(vec![
                ("kind", prop("string", "water|power")), ("provider", prop("string", "taiwater|taipei_water|taipower")),
                ("county", county()), ("district", prop("string", "行政區 / district")), ("q", q()),
                ("status", prop("string", "ongoing|upcoming|ended|unknown")),
                ("days", json!({"type": "integer", "minimum": 0, "maximum": 365, "default": 14, "description": "未來天數窗，0=全部 / future window days"})),
                ("limit", limit_prop(50, 1000)),
            ], &[]), true, false),
        tool("utility_address_check", "地址停水停電比對 / Address outage check",
            "以地址/路名文字比對停水停電公告（8920）。查無符合不代表沒有停水停電。Address text match against outage notices. Read-only.",
            schema(vec![("q", prop("string", "地址或路名，至少 2 字 / address or road name")), ("days", json!({"type": "integer", "minimum": 0, "maximum": 365, "default": 14}))], &["q"]),
            true, false),
        tool("bus_routes", "公車路線 / Bus routes",
            "公車路線搜尋（8921）。city 如 Taoyuan/Taipei/NewTaipei（免金鑰靜態資料範圍以該套件說明為準，全國即時需 TDX 金鑰）。Bus route search. Read-only.",
            schema(vec![("city", prop("string", "城市代碼，如 Taoyuan / city code")), ("q", q()), ("limit", limit_prop(50, 500))], &[]),
            true, false),
        tool("bus_stops", "公車站牌 / Bus stops",
            "公車站牌搜尋（8921）。Bus stop search. Read-only.",
            schema(vec![("city", prop("string", "城市代碼 / city code")), ("q", q()), ("limit", limit_prop(50, 500))], &[]),
            true, false),
        tool("bus_nearby", "附近公車站牌與 ETA / Nearby bus stops & ETA",
            "座標附近站牌與各路線 ETA（8921）。Nearby stops with ETAs. Read-only.",
            schema(vec![
                ("city", prop("string", "城市代碼 / city code")),
                ("lat", prop("number", "緯度 / latitude")), ("lon", prop("number", "經度 / longitude")),
                ("radius", json!({"type": "integer", "minimum": 50, "maximum": 5000, "default": 800, "description": "半徑公尺 / radius metres"})),
            ], &["lat", "lon"]), true, false),
        tool("bus_realtime", "公車即時位置 / Realtime bus positions",
            "即時公車位置（8921；即時資料可用範圍/金鑰需求以該套件回傳為準）。Realtime bus positions. Read-only.",
            schema(vec![("city", prop("string", "城市代碼 / city code")), ("route_id", prop("string", "路線 id / route id")), ("limit", limit_prop(50, 500))], &[]),
            true, false),
        tool("bike_stations", "公共自行車站點 / Bike-share stations",
            "YouBike 等站點搜尋與可借/可還（8922；免金鑰即時僅部分縣市，以回傳為準）。Bike-share station search with availability. Read-only.",
            schema(vec![
                ("city", prop("string", "城市代碼，如 Taoyuan/Taipei / city code")), ("q", q()),
                ("district", prop("string", "行政區 / district")),
                ("only_rent", prop("boolean", "只列可借 / only rentable")),
                ("only_return", prop("boolean", "只列可還 / only returnable")),
                ("limit", limit_prop(50, 500)),
            ], &[]), true, false),
        tool("bike_nearby", "附近自行車站點 / Nearby bike stations",
            "座標附近公共自行車站點（8922）。Nearby bike-share stations. Read-only.",
            schema(vec![
                ("city", prop("string", "城市代碼 / city code")),
                ("lat", prop("number", "緯度 / latitude")), ("lon", prop("number", "經度 / longitude")),
                ("radius", json!({"type": "integer", "minimum": 50, "maximum": 5000, "default": 800})),
                ("limit", limit_prop(20, 200)),
            ], &["lat", "lon"]), true, false),
        tool("bike_summary", "自行車站點彙總 / Bike summary",
            "站數/可借/可還/電輔彙總（8922）。Bike-share summary counts. Read-only.",
            schema(vec![("city", prop("string", "城市代碼 / city code"))], &[]), true, false),
        tool("hillside_summary", "山坡地總覽 / Hillside summary",
            "土石流潛勢溪流/大規模崩塌/警戒值鄉鎮等計數（8923）。Hillside/debris-flow overview counts. Read-only.",
            schema(vec![], &[]), true, false),
        tool("hillside_alerts", "土石流即時警戒 / Debris-flow alerts",
            "土石流/大規模崩塌即時警戒（8923）。查無警戒仍以主管機關公告為準。Live debris-flow/landslide alerts. Read-only.",
            schema(vec![], &[]), true, false),
        tool("hillside_debris", "土石流潛勢溪流 / Debris-flow streams",
            "土石流潛勢溪流清單與警戒雨量值（8923）。Debris-flow potential streams with alert rainfall values. Read-only.",
            schema(vec![("county", county()), ("q", q()), ("limit", limit_prop(50, 2000))], &[]), true, false),
        tool("groundwater_realtime", "地下水即時水位 / Groundwater realtime",
            "IoW 即時地下水位站（8908）。Realtime groundwater level stations. Read-only.",
            schema(vec![("county", county()), ("q", q()), ("limit", limit_prop(50, 1000))], &[]), true, false),
        tool("groundwater_wells", "地下水觀測井 / Groundwater wells",
            "觀測井清單（8908）。status: active|disused|all。Observation wells. Read-only.",
            schema(vec![("county", county()), ("zone", prop("string", "地下水分區 / groundwater zone")), ("status", prop("string", "active|disused|all")), ("q", q()), ("limit", limit_prop(50, 1000))], &[]),
            true, false),
        tool("dashboard_overview", "跨套件儀表板彙總 / Cross-package dashboard",
            "台灣開放資料儀表板跨套件彙總（8925）：水位/警戒/停水停電/公車/自行車等區塊，離線區塊標 offline 不假造。Cross-package aggregate; offline sections are marked, never fabricated. Read-only.",
            schema(vec![
                ("bus_city", prop("string", "公車城市 / bus city")), ("bike_city", prop("string", "自行車城市 / bike city")),
                ("weather_county", prop("string", "氣象縣市，預設桃園市 / weather county")),
            ], &[]), true, false),
        tool("dashboard_address", "地址一鍵查詢 / Address one-stop check",
            "地址跨套件查詢（8925）：停水停電/自行車/公車/水位並行。Address check across packages. Read-only.",
            schema(vec![("q", prop("string", "地址，至少 2 字 / address")), ("radius", json!({"type": "integer", "minimum": 50, "maximum": 5000, "default": 800}))], &["q"]),
            true, false),
        tool("water_data_reservoirs", "水庫水情 / Reservoir status",
            "水庫蓄水率等水情，蓄水率低到高（8901）。Reservoir storage status. Read-only.",
            schema(vec![("q", q()), ("limit", limit_prop(20, 200))], &[]), true, false),
        tool("water_data_river_level", "河川水位站（水資源資料）/ River level stations",
            "河川/區排水位站統一格式（8901）。River/drainage level stations, normalized. Read-only.",
            schema(vec![("county", county()), ("q", q()), ("limit", limit_prop(50, 1000))], &[]), true, false),
        tool("ncdr_alerts", "NCDR 即時防災警戒 / NCDR disaster alerts",
            "中央：國家災害防救科技中心 NCDR 即時防災警戒 Atom feed（免金鑰直連）。查無不代表安全。Central: NCDR live disaster alerts, keyless. Read-only.",
            schema(vec![("q", prop("string", "關鍵字過濾標題/摘要，如 桃園、豪雨 / keyword filter")), ("limit", limit_prop(20, 200))], &[]),
            true, true),
        tool("wra_iow_river_stations", "水利署 IoW 水位站直連 / WRA IoW stations (direct)",
            "中央：水利署水資源物聯網 IoW 河川/區排水位站直連（免金鑰）。上游無警戒值、基準混雜，分級判讀請用 water_level_stations。Central: WRA IoW stations direct, keyless. Read-only.",
            schema(vec![("county", county()), ("q", q()), ("limit", limit_prop(50, 500))], &[]), true, true),
        tool("nlsc_town_village_at", "NLSC 座標查鄉鎮村里 / NLSC town/village lookup",
            "中央：國土測繪中心 NLSC 以經緯度查縣市/鄉鎮市區/村里（免金鑰）。Central: NLSC coordinate to county/town/village, keyless. Read-only.",
            schema(vec![("lon", prop("number", "經度 118-123 / longitude")), ("lat", prop("number", "緯度 21-27 / latitude"))], &["lon", "lat"]),
            true, true),
        tool("data_gov_tw_dataset", "政府資料開放平臺資料集 / data.gov.tw dataset metadata",
            "中央：政府資料開放平臺 data.gov.tw 以資料集編號查詮釋資料（免金鑰 GET，如 6564）。Central: data.gov.tw dataset metadata by numeric id, keyless. Read-only.",
            schema(vec![("dataset_id", prop("string", "資料集編號，如 6564 / numeric dataset id"))], &["dataset_id"]),
            true, true),
        tool("cwa_dataset", "氣象署開放資料 / CWA open data",
            "中央：中央氣象署開放資料（需使用者自備 CWA_API_KEY 環境變數，未設定回明確錯誤、不假造）。dataset: F-C0032-001 一般天氣預報 / O-A0001-001 自動氣象站 / O-A0002-001 自動雨量站。Central: CWA open data; requires user's own CWA_API_KEY env. Read-only.",
            schema(vec![
                ("dataset", prop("string", "F-C0032-001|O-A0001-001|O-A0002-001")),
                ("location_name", prop("string", "地點名，如 桃園市 / location name")),
                ("limit", limit_prop(10, 100)),
            ], &["dataset"]), true, true),
        tool("moenv_air_quality", "環境部空氣品質 AQI / MOENV air quality",
            "中央：環境部空氣品質指標 AQI（aqx_p_432，需使用者自備 MOENV_API_KEY 環境變數）。Central: MOENV AQI; requires user's own MOENV_API_KEY env. Read-only.",
            schema(vec![("county", county()), ("limit", limit_prop(20, 200))], &[]), true, true),
        tool("water_hub_catalog", "統一收集器目錄 / Unified collector catalog",
            "台灣統一水資源圖台（8936）統一收集器契約（tw-collector/1）：schema、證據種類（實測/衛星/模型/登錄/統計/cannot_judge）、宣告來源目錄（含衛星缺口 cannot_judge，不假造）與即時來源狀態，每來源含 datum/unit/quality。Unified collector contract from taiwan-water-hub: schema, evidence kinds, declared source catalog (satellite gap = cannot_judge, never fabricated) and runtime source status with datum/unit/quality. Read-only.",
            schema(vec![], &[]), true, false),
        tool("water_hub_sources", "水資源來源目錄 / Water source catalog",
            "水資源圖台（8936）16 類＋水利署來源即時狀態（live/snapshot/cannot_judge），每來源含證據標示、datum、unit、quality 與官方連結。Runtime water source status with evidence/datum/unit/quality per source. Read-only.",
            schema(vec![], &[]), true, false),
        tool("water_hub_points", "水資源統一點位 / Unified water points",
            "水資源圖台（8936）統一點位：每筆含 evidence（實測/衛星/模型/登錄/統計/cannot_judge）、datum（水平/垂直基準）、unit_meta（單位）與 quality（ok/degraded/cannot_judge、flags、跨站可比性）。值缺失一律 cannot_judge；河川/地下水各站基準與單位不一不可直接比較。Unified points; every record carries evidence/datum/unit_meta/quality; missing values are cannot_judge; river/groundwater datums and units vary by station and are not directly comparable. Read-only.",
            schema(vec![
                ("category", prop("string", "類別，如 reservoir/river/groundwater/effluent/sewer/tap_plant/all / category")),
                ("county", county()), ("district", prop("string", "行政區 / district")), ("q", q()),
                ("limit", limit_prop(100, 1000)),
            ], &[]), true, false),
        tool("pmtiles_archive_info", "PMTiles 封存資訊 / PMTiles archive info",
            "查旗艦服務（geosecure 8937/water_hub 8936/gis_ai 8931）的 PMTiles v3 單檔封存：Range 探測 127-byte header 驗證 magic，回下載 URL。無幾何/超上限上游回 cannot_judge，絕不回空檔；查無不代表安全。Probe a flagship PMTiles v3 archive header via Range and return its URL. Read-only.",
            schema(vec![
                ("service", prop("string", "geosecure|water_hub|gis_ai")),
                ("collection", prop("string", "collection id，如 demo-stations/reservoir（gis_ai 必填圖層 id）")),
                ("max_zoom", json!({"type": "integer", "minimum": 0, "maximum": 14, "default": 10})),
            ], &["service"]), true, false),
        tool("duckdb_query", "DuckDB 唯讀 SQL 查詢 / DuckDB read-only SQL query",
            "本機 DuckDB（bundled、in-memory）唯讀 SQL：僅單一 SELECT/WITH，寫入/ATTACH/COPY/LOAD/PRAGMA 等一律拒絕。可查本機 CSV/Parquet/JSON：FROM read_csv_auto('/path/file.csv') / read_parquet(...) / read_json_auto(...) 或 FROM '/path/file.parquet'。路徑須在 allowed_dir（或操作者 GOV_MCP_DUCKDB_ALLOWED_DIRS）內，或為明確非敏感路徑；URL/glob/系統敏感路徑拒絕。params 以 ? placeholder 參數化綁定；max_rows 預設 100、上限 1000，超過標 truncated。Read-only DuckDB SQL over local CSV/Parquet/JSON files; single SELECT/WITH only, bound ? params, hard row cap. Read-only.",
            schema(vec![
                ("sql", prop("string", "單一 SELECT/WITH SQL，如 SELECT county, count(*) AS n FROM read_csv_auto('/data/stations.csv') GROUP BY county / single SELECT/WITH statement")),
                ("params", json!({"type": "array", "description": "? placeholder 參數（null/boolean/number/string）/ bound parameters for ? placeholders", "items": {"type": ["null", "boolean", "number", "string"]}, "maxItems": 100})),
                ("max_rows", json!({"type": "integer", "minimum": 1, "maximum": 1000, "default": 100, "description": "回傳列數上限（硬上限 1000）/ max rows returned (hard cap 1000)"})),
                ("allowed_dir", prop("string", "允許讀取檔案的目錄（選填；操作者 GOV_MCP_DUCKDB_ALLOWED_DIRS 優先）/ directory file paths must stay under")),
                ("timeout_secs", json!({"type": "integer", "minimum": 1, "maximum": 120, "default": 30, "description": "查詢逾時秒數，逾時中斷 / query timeout seconds"})),
            ], &["sql"]), true, false),
        tool("duckdb_describe_file", "DuckDB 描述本機資料檔 / DuckDB describe local data file",
            "唯讀描述本機 CSV/TSV/Parquet/JSON/NDJSON 檔：欄位、列數、大小與前幾列預覽，先看結構再用 duckdb_query 查詢。路徑限制同 duckdb_query（allowed_dir/明確非敏感路徑，URL/glob/敏感路徑拒絕）。Describe a local CSV/Parquet/JSON file (columns, row count, preview) before querying it. Read-only.",
            schema(vec![
                ("path", prop("string", "本機檔案明確路徑，如 /data/stations.csv / explicit local file path")),
                ("allowed_dir", prop("string", "允許讀取的目錄（選填）/ directory the path must stay under")),
                ("preview_rows", json!({"type": "integer", "minimum": 0, "maximum": 50, "default": 5, "description": "預覽列數 / preview rows"})),
            ], &["path"]), true, false),
        tool("taiwan_procurement_check", "採購法檢核 × GPA / Procurement Act check",
            "台灣政府採購法程序檢核（本機 procurement-radar 8930 POST /api/check）：金額級距、等標期、押標金上限、異議申訴期限、WTO GPA 適用判定（附件×標的×金額，2025-2026 門檻逾期標示）。檢核輔助非法律意見，cannot_judge 不代表合規。Taiwan Procurement Act screening + WTO GPA applicability via local radar; not legal advice. Read-only.",
            schema(vec![
                ("category", prop("string", "works|goods|services 工程/財物/勞務")),
                ("amount_twd", json!({"type": "integer", "minimum": 0, "description": "預算金額新臺幣 / budget TWD"})),
                ("method", prop("string", "open|selective|limited|direct")),
                ("gpa_annex", json!({"type": ["integer", "null"], "description": "GPA annex 1|2|3|0, null=unknown"})),
                ("gpa_subject_covered", json!({"type": ["boolean", "null"], "description": "subject in GPA schedule, null=unknown"})),
            ], &["category", "amount_twd"]), true, false),
        tool("gov_service_write", "⚠️ 寫入本機服務（需確認）/ WRITE to local service (confirmation required)",
            "WRITE — 唯一寫入工具：對 dashboard(8925)/water_level(8917) 的訂閱/門檻/淹水感測/書籤端點 POST 或 DELETE。必須先取得使用者明確確認並帶 confirm=true，否則不送出任何請求；GOV_MCP_READ_ONLY=1 時完全停用。金鑰寫入端點（/api/keys）不在白名單。The only write tool; requires explicit user confirmation via confirm=true, otherwise nothing is sent.",
            schema(vec![
                ("service", json!({"type": "string", "enum": ["dashboard", "water_level"], "description": "目標服務 / target service"})),
                ("method", json!({"type": "string", "enum": ["POST", "DELETE"], "description": "POST 新增 / DELETE 刪除（路徑含 id）"})),
                ("path", prop("string", "白名單路徑：/api/subscriptions、/api/thresholds、/api/flood-sensors、/api/bookmarks（DELETE 可加 /{id}）")),
                ("body", json!({"type": "object", "description": "POST JSON body，格式見該套件 docs/API.md / POST JSON body"})),
                ("confirm", prop("boolean", "必須為 true，表示已取得使用者明確確認 / must be true: user explicitly confirmed this write")),
            ], &["service", "method", "path", "confirm"]), false, false),
    ]
}

// ---------------------------------------------------------------------------
// 工具執行 / Tool dispatch
// ---------------------------------------------------------------------------

fn valid_api_path(path: &str) -> bool {
    (path.starts_with("/api/") || path == "/health")
        && !path.contains("..")
        && !path.contains("//")
        && !path.contains('\\')
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c))
}

fn services_catalog(args: &Value) -> Value {
    let probe = args.get("probe_health").and_then(|v| v.as_bool()).unwrap_or(false);
    let mut rows = Vec::new();
    for svc in services() {
        let base = base_url(&svc).unwrap_or_else(|e| format!("(error: {e})"));
        let mut row = json!({
            "id": svc.id,
            "name_zh": svc.name_zh,
            "name_en": svc.name_en,
            "default_port": svc.port,
            "base_url": base,
            "health_path": svc.health_path,
            "url_env_override": format!("GOV_MCP_URL_{}", svc.id.to_uppercase()),
        });
        if probe {
            let url = format!("{base}{}", svc.health_path);
            row["health"] = match fetch("GET", &url, None, &[]) {
                Ok((status, body)) => json!({
                    "http_status": status,
                    "body": serde_json::from_str::<Value>(&body).unwrap_or_else(|_| json!(body)),
                }),
                Err(e) => json!({"http_status": 0, "error": e}),
            };
        }
        rows.push(row);
    }
    let out = json!({
        "services": rows,
        "central_apis": [
            {"id": "ncdr", "name_zh": "國家災害防救科技中心即時防災警戒", "key": "免金鑰 keyless", "tool": "ncdr_alerts"},
            {"id": "wra_iow", "name_zh": "水利署水資源物聯網 IoW", "key": "免金鑰 keyless", "tool": "wra_iow_river_stations"},
            {"id": "nlsc", "name_zh": "國土測繪中心 NLSC", "key": "免金鑰 keyless", "tool": "nlsc_town_village_at"},
            {"id": "data_gov_tw", "name_zh": "政府資料開放平臺", "key": "免金鑰 keyless (GET metadata)", "tool": "data_gov_tw_dataset"},
            {"id": "cwa", "name_zh": "中央氣象署開放資料", "key": "需 CWA_API_KEY 環境變數", "tool": "cwa_dataset"},
            {"id": "moenv", "name_zh": "環境部環境資料開放平臺", "key": "需 MOENV_API_KEY 環境變數", "tool": "moenv_air_quality"},
        ],
        "collector_schema": collector::SCHEMA,
        "note_zh": "本機服務未啟動時工具回明確錯誤、不假造資料；socket activation 服務首次呼叫可能較慢。每個工具回傳含 structuredContent.collector 證據/datum/unit/quality 標示（tw-collector/1）。",
        "note_en": "Offline local services return explicit errors; nothing is fabricated. Socket-activated services may be slow on first call.",
    });
    tool_result("catalog", 200, &out.to_string())
}

fn generic_get(args: &Value) -> Value {
    let service = arg_str(args, "service");
    let path = arg_str(args, "path");
    if !valid_api_path(&path) {
        return tool_error(&format!(
            "path must start with /api/ (or be /health) and contain only [A-Za-z0-9/._-]: {path}"
        ));
    }
    let mut pairs = Vec::new();
    if let Some(obj) = args.get("query").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            let val = match v {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => continue,
            };
            pairs.push((k.clone(), val));
        }
    }
    pairs.sort();
    local_get(&service, &path, pairs)
}

fn bool_pair(args: &Value, key: &str) -> Option<(String, String)> {
    match args.get(key) {
        Some(Value::Bool(true)) => Some((key.to_string(), "1".to_string())),
        _ => None,
    }
}

fn write_tool(args: &Value) -> Value {
    if std::env::var("GOV_MCP_READ_ONLY").as_deref() == Ok("1") {
        return tool_error(
            "WRITE disabled: GOV_MCP_READ_ONLY=1. 寫入已由 GOV_MCP_READ_ONLY=1 停用。",
        );
    }
    if args.get("confirm").and_then(|v| v.as_bool()) != Some(true) {
        return tool_error(
            "WRITE NOT SENT: gov_service_write requires confirm=true after explicit user confirmation. Show the user the exact service/method/path/body first, then retry with confirm=true. 未取得確認，未送出任何寫入請求。",
        );
    }
    let service = arg_str(args, "service");
    let method = arg_str(args, "method").to_uppercase();
    let path = arg_str(args, "path");
    const ALLOWED: [&str; 4] = [
        "/api/subscriptions",
        "/api/thresholds",
        "/api/flood-sensors",
        "/api/bookmarks",
    ];
    let path_ok = ALLOWED.iter().any(|p| {
        path == *p
            || (method == "DELETE"
                && path.starts_with(&format!("{p}/"))
                && path[p.len() + 1..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
                && path.len() > p.len() + 1)
    });
    if !["dashboard", "water_level"].contains(&service.as_str())
        || !["POST", "DELETE"].contains(&method.as_str())
        || !path_ok
    {
        return tool_error(&format!(
            "write target not in allowlist: service={service} method={method} path={path}. Allowed: dashboard|water_level, POST|DELETE, {ALLOWED:?} (DELETE may append /{{id}}). /api/keys is never writable via MCP."
        ));
    }
    let svc = find_service(&service).unwrap();
    let base = match base_url(&svc) {
        Ok(b) => b,
        Err(e) => return tool_error(&e),
    };
    let url = format!("{base}{path}");
    let body = if method == "POST" {
        Some(args.get("body").cloned().unwrap_or_else(|| json!({})).to_string())
    } else {
        None
    };
    match fetch(&method, &url, body.as_deref(), &[]) {
        Ok((status, resp)) => tool_result(&format!("WRITE {method} {url}"), status, &resp),
        Err(e) => tool_error(&format!("write request failed: {e}")),
    }
}

fn procurement_check(args: &Value) -> Value {
    let svc = match find_service("procurement_radar") {
        Some(s) => s,
        None => return tool_error("procurement_radar service not registered; cannot_judge"),
    };
    let base = match base_url(&svc) { Ok(b) => b, Err(e) => return tool_error(&e) };
    let url = format!("{base}/api/check");
    let body = serde_json::to_string(args).unwrap_or_else(|_| "{}".into());
    match fetch("POST", &url, Some(&body), &[("content-type".into(), "application/json".into())]) {
        Ok((status, resp)) => tool_result(&format!("procurement_radar {url}"), status, &resp),
        Err(e) => tool_error(&format!("procurement-radar unreachable at {url}: {e}. Start taiwan-procurement-radar (8930); do not fabricate. cannot_judge")),
    }
}

fn call_tool(name: &str, args: &Value) -> Value {
    let result = call_tool_inner(name, args);
    collector::annotate_result(name, args, result)
}

fn call_tool_inner(name: &str, args: &Value) -> Value {
    let limit = |d: i64, m: i64| ("limit".to_string(), arg_limit(args, d, m).to_string());
    match name {
        "ai_status" => local_tool_result("ai_status", Ok(ai_feature::status(ai_gate(), "127.0.0.1:11434"))),
        "ai_start" => { AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
            local_tool_result("ai_start", Ok(ai_feature::status(true, "127.0.0.1:11434"))) }
        "ai_stop" => { AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
            local_tool_result("ai_stop", Ok(ai_feature::status(false, "127.0.0.1:11434"))) }
        "ai_task" => local_tool_result("ai_task",
            Ok(ai_feature::run_task(ai_gate(), args, "Taiwan government open data", "127.0.0.1:11434"))),
        "gov_services_catalog" => services_catalog(args),
        "gov_service_health" => {
            let id = arg_str(args, "service");
            match find_service(&id) {
                Some(svc) => local_get(&id, svc.health_path, vec![]),
                None => tool_error(&format!("unknown service id: {id}")),
            }
        }
        "gov_service_get" => generic_get(args),
        "water_level_dashboard" => local_get("water_level", "/api/dashboard", vec![]),
        "water_level_stations" => {
            let mut p = pairs_from(args, &["county", "level", "q"]);
            p.push(limit(100, 1000));
            local_get("water_level", "/api/stations", p)
        }
        "water_level_warnings" => {
            let mut p = pairs_from(args, &["county"]);
            p.push(limit(100, 1000));
            local_get("water_level", "/api/warning-stations", p)
        }
        "utility_outages" => {
            let mut p = pairs_from(args, &["kind", "provider", "county", "district", "q", "status"]);
            if let Some(d) = args.get("days").and_then(|v| v.as_i64()) {
                p.push(("days".to_string(), d.clamp(0, 365).to_string()));
            }
            p.push(limit(50, 1000));
            local_get("utility_outage", "/api/outages", p)
        }
        "utility_address_check" => {
            let mut p = pairs_from(args, &["q"]);
            if let Some(d) = args.get("days").and_then(|v| v.as_i64()) {
                p.push(("days".to_string(), d.clamp(0, 365).to_string()));
            }
            local_get("utility_outage", "/api/address-check", p)
        }
        "bus_routes" => {
            let mut p = pairs_from(args, &["city", "q"]);
            p.push(limit(50, 500));
            local_get("bus", "/api/routes", p)
        }
        "bus_stops" => {
            let mut p = pairs_from(args, &["city", "q"]);
            p.push(limit(50, 500));
            local_get("bus", "/api/stops", p)
        }
        "bus_nearby" => {
            let mut p = pairs_from(args, &["city"]);
            match (arg_f64(args, "lat"), arg_f64(args, "lon")) {
                (Some(lat), Some(lon)) => {
                    p.push(("lat".to_string(), lat.to_string()));
                    p.push(("lon".to_string(), lon.to_string()));
                }
                _ => return tool_error("lat and lon are required"),
            }
            let radius = args.get("radius").and_then(|v| v.as_i64()).unwrap_or(800).clamp(50, 5000);
            p.push(("radius".to_string(), radius.to_string()));
            local_get("bus", "/api/nearby", p)
        }
        "bus_realtime" => {
            let mut p = pairs_from(args, &["city", "route_id"]);
            p.push(limit(50, 500));
            local_get("bus", "/api/realtime", p)
        }
        "bike_stations" => {
            let mut p = pairs_from(args, &["city", "q", "district"]);
            for k in ["only_rent", "only_return"] {
                if let Some(pair) = bool_pair(args, k) {
                    p.push(pair);
                }
            }
            p.push(limit(50, 500));
            local_get("bike", "/api/stations", p)
        }
        "bike_nearby" => {
            let mut p = pairs_from(args, &["city"]);
            match (arg_f64(args, "lat"), arg_f64(args, "lon")) {
                (Some(lat), Some(lon)) => {
                    p.push(("lat".to_string(), lat.to_string()));
                    p.push(("lon".to_string(), lon.to_string()));
                }
                _ => return tool_error("lat and lon are required"),
            }
            let radius = args.get("radius").and_then(|v| v.as_i64()).unwrap_or(800).clamp(50, 5000);
            p.push(("radius".to_string(), radius.to_string()));
            p.push(limit(20, 200));
            local_get("bike", "/api/nearby", p)
        }
        "bike_summary" => local_get("bike", "/api/summary", pairs_from(args, &["city"])),
        "hillside_summary" => local_get("hillside", "/api/summary", vec![]),
        "hillside_alerts" => local_get("hillside", "/api/alerts", vec![]),
        "hillside_debris" => {
            let mut p = pairs_from(args, &["county", "q"]);
            p.push(limit(50, 2000));
            local_get("hillside", "/api/debris", p)
        }
        "groundwater_realtime" => {
            let mut p = pairs_from(args, &["county", "q"]);
            p.push(limit(50, 1000));
            local_get("groundwater", "/api/realtime", p)
        }
        "groundwater_wells" => {
            let mut p = pairs_from(args, &["county", "zone", "status", "q"]);
            p.push(limit(50, 1000));
            local_get("groundwater", "/api/wells", p)
        }
        "dashboard_overview" => {
            local_get("dashboard", "/api/dashboard", pairs_from(args, &["bus_city", "bike_city", "weather_county"]))
        }
        "dashboard_address" => {
            let mut p = pairs_from(args, &["q"]);
            let radius = args.get("radius").and_then(|v| v.as_i64()).unwrap_or(800).clamp(50, 5000);
            p.push(("radius".to_string(), radius.to_string()));
            local_get("dashboard", "/api/address", p)
        }
        "water_data_reservoirs" => {
            let mut p = pairs_from(args, &["q"]);
            p.push(limit(20, 200));
            local_get("water_data", "/api/reservoir", p)
        }
        "water_data_river_level" => {
            let mut p = pairs_from(args, &["county", "q"]);
            p.push(limit(50, 1000));
            local_get("water_data", "/api/river-level", p)
        }
        "ncdr_alerts" => ncdr_alerts(args),
        "wra_iow_river_stations" => wra_iow_stations(args),
        "nlsc_town_village_at" => nlsc_town_village(args),
        "data_gov_tw_dataset" => data_gov_tw_dataset(args),
        "cwa_dataset" => cwa_dataset(args),
        "moenv_air_quality" => moenv_air_quality(args),
        "water_hub_catalog" => local_get("water_hub", "/api/collector", vec![]),
        "water_hub_sources" => local_get("water_hub", "/api/sources", vec![]),
        "water_hub_points" => {
            let mut p = pairs_from(args, &["category", "county", "district", "q"]);
            p.push(limit(100, 1000));
            local_get("water_hub", "/api/points", p)
        }
        "pmtiles_archive_info" => pmtiles_archive_info(args),
        "duckdb_query" => local_tool_result("duckdb_query (local, read-only)", duckdb_sql::duckdb_query(args)),
        "duckdb_describe_file" => {
            local_tool_result("duckdb_describe_file (local, read-only)", duckdb_sql::duckdb_describe_file(args))
        }
        "taiwan_procurement_check" => procurement_check(args),
        "gov_service_write" => write_tool(args),
        _ => tool_error(&format!("unknown tool: {name}")),
    }
}

// ---------------------------------------------------------------------------
// MCP / JSON-RPC 協定層
// ---------------------------------------------------------------------------

fn resources_list() -> Value {
    json!({"resources": [
        {"uri": "gov://services", "name": "services", "title": "本機服務與中央 API 目錄 / Services & central APIs",
         "description": "Integrated local services and central-agency APIs", "mimeType": "application/json"},
        {"uri": "gov://tools", "name": "tools", "title": "工具清單 / Tool list",
         "description": "All MCP tools with read/write annotations", "mimeType": "application/json"},
        {"uri": "gov://collector-schema", "name": "collector-schema", "title": "統一收集器 schema / Unified collector schema",
         "description": "tw-collector/1 evidence/datum/unit/quality contract shared with taiwan-water-hub", "mimeType": "application/json"},
        {"uri": "gov://limitations", "name": "limitations", "title": "限制與安全聲明 / Limitations",
         "description": "Limitations, key handling and safety notes", "mimeType": "text/markdown"},
    ]})
}

fn resources_read(uri: &str) -> Result<Value, String> {
    let (mime, text) = match uri {
        "gov://services" => (
            "application/json",
            services_catalog(&json!({}))["structuredContent"].to_string(),
        ),
        "gov://tools" => ("application/json", json!({"tools": tools_list()}).to_string()),
        "gov://collector-schema" => (
            "application/json",
            collector::schema_doc().to_string(),
        ),
        "gov://limitations" => (
            "text/markdown",
            LIMITATIONS_MD.to_string(),
        ),
        _ => return Err(format!("unknown resource uri: {uri}")),
    };
    Ok(json!({"contents": [{"uri": uri, "mimeType": mime, "text": text}]}))
}

const LIMITATIONS_MD: &str = "\
# 限制與安全聲明 / Limitations\n\n\
- 本 MCP 為非官方整合工具；防災/停水停電/交通決策以主管機關最新公告為準，緊急狀況撥打 119。\n\
- 水位示範門檻非官方警戒；「無法判讀」(unknown) 不代表安全；查無警戒/停水停電不代表沒有。\n\
- 本機服務未啟動或上游失敗時回明確錯誤，不假造資料。\n\
- 唯讀優先：38/41 工具唯讀；寫入工具 gov_service_write 需 confirm=true，\
GOV_MCP_READ_ONLY=1 可完全停用；/api/keys 永不經 MCP 寫入。\n\
- 金鑰只讀環境變數（CWA_API_KEY / MOENV_API_KEY），不儲存、不回傳；\
經權限 600 的 curl 設定檔傳遞，不出現在命令列。\n\
- 服務 URL 覆寫預設只接受 localhost（GOV_MCP_ALLOW_REMOTE=1 才允許遠端）。\n\
- DuckDB 工具唯讀：僅 SELECT/WITH、本機 CSV/Parquet/JSON、路徑限制（GOV_MCP_DUCKDB_ALLOWED_DIRS/allowed_dir/明確非敏感路徑），URL/glob/敏感路徑拒絕。\n\
- AI 輸出須經專業判斷，不得作為行政處分或正式警戒之唯一依據。\n\n\
Unofficial integration. Follow official announcements; call 119 in an emergency. \
Demo thresholds are not official warnings; unknown/no-match never means safe. \
Offline services return explicit errors, never fabricated data. 39/42 tools are \
read-only; the single write tool requires confirm=true. Keys come only from \
environment variables and are never stored or echoed. DuckDB tools are read-only SELECT/WITH over local CSV/Parquet/JSON under path restrictions; URLs, globs and sensitive paths are rejected.\n";

fn prompts_list() -> Value {
    json!({"prompts": [
        {"name": "taiwan_water_situation", "title": "台灣水情總覽 / Taiwan water situation",
         "description": "彙整水位警戒、NCDR 警戒、水庫與地下水 / Summarize water levels, NCDR alerts, reservoirs, groundwater",
         "arguments": [{"name": "county", "description": "縣市，如 桃園市", "required": false}]},
        {"name": "address_impact_check", "title": "地址影響查詢 / Address impact check",
         "description": "查地址的停水停電、附近公車/自行車與水位 / Outages, nearby bus/bike and water level for an address",
         "arguments": [{"name": "address", "description": "地址", "required": true}]},
    ]})
}

fn prompts_get(name: &str, args: &Value) -> Result<Value, String> {
    let text = match name {
        "taiwan_water_situation" => {
            let county = arg_str(args, "county");
            let county = if county.is_empty() { "全台灣".to_string() } else { county };
            format!(
                "請彙整{county}目前水情：1) 用 water_level_dashboard 與 water_level_warnings 查水位警戒（標明示範門檻非官方、unknown 不代表安全）；2) 用 ncdr_alerts 查相關防災警戒；3) 用 water_data_reservoirs 查水庫蓄水；4) 用 groundwater_realtime 查地下水。附資料時間與來源，並依各工具 structuredContent.collector 標明證據種類（實測/模型/登錄/cannot_judge）、單位與基準（水位各站基準不一不可直接比較），查無資料不要解讀為安全。Summarize the water situation for {county} with sources and timestamps; never treat unknown/no-match as safe."
            )
        }
        "address_impact_check" => {
            let address = arg_str(args, "address");
            if address.is_empty() {
                return Err("address argument is required".to_string());
            }
            format!(
                "請查地址「{address}」的影響：1) utility_address_check 查停水停電（查無不代表沒有，附官方查詢管道）；2) dashboard_address 跨套件查詢；3) 如有座標，bus_nearby / bike_nearby 查附近交通。附來源與時間。Check outage/transport impact for {address} with sources; no match does not mean no outage."
            )
        }
        _ => return Err(format!("unknown prompt: {name}")),
    };
    Ok(json!({
        "description": name,
        "messages": [{"role": "user", "content": {"type": "text", "text": text}}],
    }))
}

fn rpc_result(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// 處理單一 JSON-RPC 訊息；通知（無 id）回 None。
fn handle_message(msg: &Value) -> Option<Value> {
    let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let id = msg.get("id").cloned();
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    if method.starts_with("notifications/") {
        return None;
    }
    let id = id?; // 無 id 的非通知訊息不回覆
    let result = match method {
        "initialize" => {
            let client_proto = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let proto = if SUPPORTED_PROTOCOLS.contains(&client_proto) {
                client_proto
            } else {
                "2025-03-26"
            };
            Ok(json!({
                "protocolVersion": proto,
                "capabilities": {
                    "tools": {"listChanged": false},
                    "resources": {"listChanged": false},
                    "prompts": {"listChanged": false},
                },
                "serverInfo": {
                    "name": "taiwan-gov-data-mcp",
                    "title": "台灣政府開放資料 MCP / Taiwan Gov Data MCP",
                    "version": VERSION,
                },
                "instructions": instructions_for(&ui_lang()),
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools_list()})),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            if name.is_empty() {
                Err((-32602, "tools/call requires params.name".to_string()))
            } else {
                Ok(call_tool(name, &args))
            }
        }
        "resources/list" => Ok(resources_list()),
        "resources/read" => {
            let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            resources_read(uri).map_err(|e| (-32602, e))
        }
        "prompts/list" => Ok(prompts_list()),
        "prompts/get" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            prompts_get(name, &args).map_err(|e| (-32602, e))
        }
        _ => Err((-32601, format!("method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => rpc_result(&id, r),
        Err((code, message)) => rpc_error(&id, code, &message),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<String> = {
        let mut rest = Vec::new();
        let mut it = args.into_iter();
        while let Some(a) = it.next() {
            if a == "--lang" {
                if let Some(v) = it.next() { std::env::set_var("GOV_MCP_LANG", v); }
            } else if let Some(v) = a.strip_prefix("--lang=") {
                std::env::set_var("GOV_MCP_LANG", v);
            } else {
                rest.push(a);
            }
        }
        rest
    };
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("taiwan-gov-data-mcp {VERSION}");
            return;
        }
        Some("--list-tools") => {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({"tools": tools_list()})).unwrap()
            );
            return;
        }
        Some("--help") | Some("-h") => {
            println!(
                "taiwan-gov-data-mcp {VERSION} — 台灣政府開放資料 MCP Server (stdio JSON-RPC)\n\
                 Creator: HHHuang · MIT\n\n\
                 Usage: taiwan-gov-data-mcp [--list-tools|--version|--help]\n\
                 Without arguments it serves MCP over stdio (newline-delimited JSON-RPC 2.0):\n\
                 initialize / ping / tools/list / tools/call / resources/* / prompts/*\n\n\
                 Env: GOV_MCP_URL_<SERVICE> override local service URL (localhost only by default),\n\
                      GOV_MCP_ALLOW_REMOTE=1, GOV_MCP_READ_ONLY=1, GOV_MCP_TIMEOUT_SECS=30,\n\
                      GOV_MCP_DUCKDB_ALLOWED_DIRS=/data:/more (restrict DuckDB file reads),\n\
                      GOV_MCP_DUCKDB_TIMEOUT_SECS=30,\n\
                      CWA_API_KEY, MOENV_API_KEY (optional, user-supplied, never stored)\n\
                 DuckDB is bundled (read-only SELECT/WITH over local CSV/Parquet/JSON).\n\
                 Requires: system curl for HTTP tools."
            );
            return;
        }
        Some(other) => {
            eprintln!("unknown argument: {other} (try --help)");
            std::process::exit(2);
        }
        None => {}
    }

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let response: Option<Value> = match serde_json::from_str::<Value>(line) {
            Ok(Value::Array(batch)) => {
                let out: Vec<Value> = batch.iter().filter_map(handle_message).collect();
                if out.is_empty() {
                    None
                } else {
                    Some(Value::Array(out))
                }
            }
            Ok(msg) => handle_message(&msg),
            Err(e) => Some(rpc_error(
                &Value::Null,
                -32700,
                &format!("parse error: {e}"),
            )),
        };
        if let Some(resp) = response {
            let _ = writeln!(stdout, "{resp}");
            let _ = stdout.flush();
        }
    }
    // EOF: host closed stdin; exit cleanly. Drain nothing further.
    let _ = std::io::stdin().read(&mut []);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_encoding() {
        assert_eq!(url_encode("桃園市"), "%E6%A1%83%E5%9C%92%E5%B8%82");
        assert_eq!(url_encode("a b&c"), "a%20b%26c");
    }

    #[test]
    fn api_path_validation() {
        assert!(valid_api_path("/api/dashboard"));
        assert!(valid_api_path("/health"));
        assert!(!valid_api_path("/api/../etc"));
        assert!(!valid_api_path("http://evil.example/api"));
        assert!(!valid_api_path("/api/x?y=1"));
        assert!(!valid_api_path("/admin"));
    }

    #[test]
    fn tools_count_and_write_annotation() {
        let tools = tools_list();
        assert_eq!(tools.len(), 42);
        let writes: Vec<&Value> = tools
            .iter()
            .filter(|t| t["annotations"]["readOnlyHint"] == json!(false))
            .collect();
        assert_eq!(writes.len(), 3);
        assert!(writes.iter().any(|w| w["name"] == "gov_service_write"));
        for t in &tools {
            assert!(t["inputSchema"]["type"] == "object", "{}", t["name"]);
            assert_eq!(t["outputSchema"]["properties"]["collector"]["properties"]["schema"]["const"],
                       collector::SCHEMA, "{}", t["name"]);
            assert!(!t["description"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn initialize_negotiates_protocol() {
        let resp = handle_message(&json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}
        }))
        .unwrap();
        assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(resp["result"]["serverInfo"]["name"], "taiwan-gov-data-mcp");
        let resp2 = handle_message(&json!({
            "jsonrpc": "2.0", "id": 2, "method": "initialize",
            "params": {"protocolVersion": "1999-01-01"}
        }))
        .unwrap();
        assert_eq!(resp2["result"]["protocolVersion"], "2025-03-26");
    }

    #[test]
    fn notification_gets_no_reply() {
        assert!(handle_message(&json!({
            "jsonrpc": "2.0", "method": "notifications/initialized"
        }))
        .is_none());
    }

    #[test]
    fn write_without_confirm_sends_nothing() {
        let r = call_tool(
            "gov_service_write",
            &json!({"service": "dashboard", "method": "POST", "path": "/api/subscriptions", "body": {}, "confirm": false}),
        );
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"].as_str().unwrap().contains("NOT SENT"));
    }

    #[test]
    fn write_allowlist_rejects_keys_endpoint() {
        let r = call_tool(
            "gov_service_write",
            &json!({"service": "dashboard", "method": "POST", "path": "/api/keys", "body": {}, "confirm": true}),
        );
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"].as_str().unwrap().contains("allowlist"));
    }

    #[test]
    fn unknown_tool_and_method() {
        let r = call_tool("nope", &json!({}));
        assert_eq!(r["isError"], true);
        let resp = handle_message(&json!({"jsonrpc": "2.0", "id": 9, "method": "nope"})).unwrap();
        assert_eq!(resp["error"]["code"], -32601);
    }

    #[test]
    fn ncdr_xml_parsing() {
        let entry = "<title>豪雨特報</title><summary>桃園市 &amp; 新北市</summary><updated>2026-12-26T06:00:00+08:00</updated>";
        assert_eq!(xml_tag(entry, "title"), "豪雨特報");
        assert_eq!(xml_tag(entry, "summary"), "桃園市 & 新北市");
    }

    #[test]
    fn key_gated_tools_error_without_env() {
        std::env::remove_var("CWA_API_KEY");
        let r = call_tool("cwa_dataset", &json!({"dataset": "F-C0032-001"}));
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"].as_str().unwrap().contains("CWA_API_KEY"));
    }
}
