//! DuckDB 唯讀 SQL 工具 / Read-only DuckDB SQL tools (v1.1.0)
//!
//! 安全模型 / Security model (defense in depth, fail-closed):
//! 1. SQL 白名單：單一敘述、首字必須 SELECT 或 WITH；寫入/管理關鍵字
//!    (INSERT/UPDATE/DELETE/DROP/CREATE/ALTER/ATTACH/COPY/LOAD/INSTALL/
//!    PRAGMA/EXPORT/INTO 等) 一律拒絕。字串常值與註解先遮罩再掃描，
//!    避免以註解/字串藏匿第二敘述。
//! 2. 檔案存取：只允許 read_csv/read_csv_auto/read_parquet/read_json/
//!    read_json_auto/read_ndjson* 與 FROM 'file' replacement scan，
//!    副檔名限 csv/tsv/parquet/json/ndjson/jsonl(+gz/zst)。
//!    URL (http/s3/…) 與 glob (* ? [) 一律拒絕；read_text/read_blob/
//!    glob/getenv/*_scan 等危險函式一律拒絕。
//! 3. 路徑限制：GOV_MCP_DUCKDB_ALLOWED_DIRS（冒號分隔，操作者設定）
//!    優先；否則可用參數 allowed_dir 指定目錄；兩者皆無時只允許
//!    明確路徑，且系統/敏感路徑（/etc /proc /sys /dev /root /usr /var
//!    非 tmp、~/.ssh ~/.config ~/.gnupg ~/.aws ~/.cargo、.env/credential/
//!    secret/token/password/*.key/*.pem/*.kdbx 等）永遠拒絕。
//!    路徑經 canonicalize（解 symlink）後再檢查。
//! 4. DuckDB 本身：in-memory、autoinstall/autoload extension 關閉、
//!    community/unsigned extension 關閉、無檔案引用時
//!    enable_external_access=false、有檔案時以 allowed_directories
//!    鎖定已驗證目錄並 lock_configuration、max_memory 512MB、
//!    threads 4、查詢逾時以 interrupt 中斷。
//! 5. 參數化：params 陣列以 ? placeholder 綁定（不做字串拼接）；
//!    max_rows 上限 1000（預設 100），以 LIMIT max_rows+1 包裝並標
//!    truncated。查詢不寫入任何檔案、不修改來源檔。
//!
//! English: single SELECT/WITH statement only; write/admin keywords and
//! dangerous functions rejected after masking strings/comments; local
//! CSV/Parquet/JSON files only, under an operator/user-specified
//! directory or an explicit non-sensitive path; no URLs or globs;
//! in-memory DuckDB with extension autoload off, external access off
//! unless validated files are referenced, memory/thread/time caps,
//! bound parameters, and a hard row cap.

use serde_json::{json, Map, Value};
use std::path::{Component, Path, PathBuf};

const MAX_SQL_CHARS: usize = 20_000;
const MAX_PARAMS: usize = 100;
const DEFAULT_MAX_ROWS: i64 = 100;
const HARD_MAX_ROWS: i64 = 1_000;

const BANNED_KEYWORDS: &[&str] = &[
    "INSERT",
    "UPDATE",
    "DELETE",
    "DROP",
    "CREATE",
    "ALTER",
    "ATTACH",
    "DETACH",
    "COPY",
    "LOAD",
    "INSTALL",
    "PRAGMA",
    "EXPORT",
    "IMPORT",
    "VACUUM",
    "CHECKPOINT",
    "MERGE",
    "TRUNCATE",
    "GRANT",
    "REVOKE",
    "INTO",
    "CALL",
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
    "TRANSACTION",
    "SAVEPOINT",
    "PREPARE",
    "EXECUTE",
    "DEALLOCATE",
    "DESCRIBE",
    "EXPLAIN",
    "SHOW",
    "USE",
    "SECRET",
    "EXTENSION",
    "FORCE",
    "UPSERT",
    "REINDEX",
    "CLUSTER",
    "LOCK",
    "UNLOCK",
    "RESET",
];

const BANNED_FUNCTIONS: &[&str] = &[
    "read_text",
    "read_blob",
    "read_file",
    "glob",
    "getenv",
    "current_setting",
    "duckdb_settings",
    "duckdb_databases",
    "duckdb_extensions",
    "duckdb_functions",
    "duckdb_tables",
    "duckdb_columns",
    "duckdb_schemas",
    "duckdb_types",
    "st_read",
    "st_read_osm",
    "st_read_meta",
    "parquet_file_metadata",
    "parquet_kv_metadata",
    "parquet_schema",
    "parquet_bloom_probe",
    "sqlite_scan",
    "sqlite_attach",
    "postgres_scan",
    "postgres_attach",
    "mysql_scan",
    "mysql_attach",
    "iceberg_scan",
    "delta_scan",
    "http_get",
    "http_post",
    "read_xlsx",
    "excel_scan",
];

const FILE_READERS: &[&str] = &[
    "read_csv",
    "read_csv_auto",
    "csv_scan",
    "read_parquet",
    "parquet_scan",
    "read_json",
    "read_json_auto",
    "read_json_objects",
    "read_ndjson",
    "read_ndjson_auto",
    "read_jsonl",
];

// ---------------------------------------------------------------------------
// SQL 遮罩與白名單 / SQL masking + allowlist
// ---------------------------------------------------------------------------

struct Masked {
    /// SQL with string literals replaced by '', quoted idents by "",
    /// comments by spaces. Keywords/semicolons are scanned on this.
    code: String,
    literals: Vec<String>,
}

fn mask_sql(sql: &str) -> Result<Masked, String> {
    let chars: Vec<char> = sql.chars().collect();
    let mut code = String::with_capacity(sql.len());
    let mut literals = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or('\0');
        if c == '-' && next == '-' {
            while i < chars.len() && chars[i] != '\n' {
                code.push(' ');
                i += 1;
            }
        } else if c == '/' && next == '*' {
            let start = i;
            i += 2;
            let mut closed = false;
            while i + 1 < chars.len() {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err("unterminated /* comment in SQL".to_string());
            }
            for _ in start..i {
                code.push(' ');
            }
        } else if c == '\'' {
            i += 1;
            let mut lit = String::new();
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if chars.get(i + 1) == Some(&'\'') {
                        lit.push('\'');
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    lit.push(chars[i]);
                    i += 1;
                }
            }
            if !closed {
                return Err("unterminated string literal in SQL".to_string());
            }
            literals.push(lit);
            code.push_str("''");
        } else if c == '"' {
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '"' {
                    if chars.get(i + 1) == Some(&'"') {
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            if !closed {
                return Err("unterminated quoted identifier in SQL".to_string());
            }
            code.push_str("\"\"");
        } else if c == '`' {
            return Err(
                "backtick quoting is not allowed; use double quotes for identifiers".to_string(),
            );
        } else if c == '$' && (next == '$' || next.is_ascii_alphanumeric() || next == '_') {
            return Err(
                "dollar-quoting / $n parameters are not allowed; use ? placeholders with params"
                    .to_string(),
            );
        } else {
            code.push(c);
            i += 1;
        }
    }
    Ok(Masked { code, literals })
}

fn words(code: &str) -> Vec<(String, usize)> {
    // (UPPERCASE word, byte index just after the word)
    let mut out = Vec::new();
    let bytes = code.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            out.push((code[start..i].to_ascii_uppercase(), i));
        } else {
            i += 1;
        }
    }
    out
}

/// Validate SQL shape; returns (clean_sql_without_trailing_semicolon,
/// string literals). File-path validation is separate.
fn validate_sql(sql: &str) -> Result<(String, Vec<String>), String> {
    let sql = sql.trim();
    if sql.is_empty() {
        return Err("sql is required / sql 為必填".to_string());
    }
    if sql.chars().count() > MAX_SQL_CHARS {
        return Err(format!("sql too long (max {MAX_SQL_CHARS} chars)"));
    }
    let masked = mask_sql(sql)?;
    let code_trimmed = masked.code.trim_end();
    let code = code_trimmed.strip_suffix(';').unwrap_or(code_trimmed);
    if code.contains(';') {
        return Err(
            "only a single SQL statement is allowed (semicolons inside the statement are rejected)"
                .to_string(),
        );
    }
    let ws = words(code);
    let first = ws.first().map(|w| w.0.as_str()).unwrap_or("");
    if first != "SELECT" && first != "WITH" {
        return Err(format!(
            "read-only allowlist: SQL must start with SELECT or WITH (got {first}); writes/admin statements are rejected / 唯讀白名單：僅允許 SELECT/WITH"
        ));
    }
    if first == "WITH" && !ws.iter().any(|w| w.0 == "SELECT") {
        return Err("WITH must contain a SELECT".to_string());
    }
    for (word, after) in &ws {
        let is_function_call = code[*after..].trim_start().starts_with('(');
        if BANNED_KEYWORDS.contains(&word.as_str()) && !is_function_call {
            return Err(format!(
                "keyword {word} is not allowed in read-only DuckDB queries / 唯讀查詢不允許 {word}"
            ));
        }
        if word == "REPLACE" && ws.iter().any(|w| w.0 == "INTO") {
            return Err("REPLACE INTO is not allowed".to_string());
        }
        if is_function_call {
            let lower = word.to_ascii_lowercase();
            if BANNED_FUNCTIONS.contains(&lower.as_str())
                || lower.starts_with("pragma_")
                || (lower.ends_with("_scan") && !FILE_READERS.contains(&lower.as_str()))
                || (lower.starts_with("read_") && !FILE_READERS.contains(&lower.as_str()))
            {
                return Err(format!(
                    "function {lower}() is not allowed; allowed file readers: {}",
                    FILE_READERS.join(", ")
                ));
            }
            if FILE_READERS.contains(&lower.as_str()) {
                // First argument must be a string literal or ? placeholder,
                // never a dynamic expression/column.
                let rest = code[*after..].trim_start();
                let rest = rest.strip_prefix('(').unwrap_or(rest).trim_start();
                if !(rest.starts_with("''") || rest.starts_with('?')) {
                    return Err(format!(
                        "{lower}() first argument must be an explicit file-path string literal or ? parameter"
                    ));
                }
            }
        }
    }
    // Clean SQL: original text minus one trailing semicolon.
    let clean = sql.strip_suffix(';').unwrap_or(sql).trim_end().to_string();
    Ok((clean, masked.literals))
}

// ---------------------------------------------------------------------------
// 路徑驗證 / Path validation
// ---------------------------------------------------------------------------

fn data_extension(path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    let base = lower
        .strip_suffix(".gz")
        .or_else(|| lower.strip_suffix(".zst"))
        .or_else(|| lower.strip_suffix(".gzip"))
        .unwrap_or(&lower);
    for ext in ["csv", "tsv", "parquet", "json", "ndjson", "jsonl"] {
        if base.ends_with(&format!(".{ext}")) {
            return Some(ext.to_string());
        }
    }
    None
}

fn looks_like_path(lit: &str) -> bool {
    let l = lit.trim();
    if data_extension(l).is_some() {
        return true;
    }
    if l.starts_with('/') || l.starts_with("./") || l.starts_with("../") || l.starts_with("~/") {
        return true;
    }
    // relative path with a dotted final segment, e.g. data/foo.txt
    if l.contains('/') {
        if let Some(last) = l.rsplit('/').next() {
            if last.contains('.') {
                return true;
            }
        }
    }
    false
}

fn is_url(lit: &str) -> bool {
    let l = lit.trim().to_ascii_lowercase();
    l.contains("://")
        || [
            "s3:", "gs:", "gcs:", "azure:", "abfs:", "abfss:", "http:", "https:", "ftp:",
        ]
        .iter()
        .any(|p| l.starts_with(p))
}

fn sensitive_reason(canonical: &Path) -> Option<String> {
    let s = canonical.to_string_lossy().replace('\\', "/");
    let lower = s.to_ascii_lowercase();
    for prefix in [
        "/etc/",
        "/proc/",
        "/sys/",
        "/dev/",
        "/boot/",
        "/root/",
        "/usr/",
        "/bin/",
        "/sbin/",
        "/lib/",
        "/lib64/",
        "/private/etc/",
    ] {
        if lower.starts_with(prefix) || lower == prefix.trim_end_matches('/') {
            return Some(format!("system path {prefix}"));
        }
    }
    if lower.starts_with("/var/")
        && !lower.starts_with("/var/tmp/")
        && !lower.starts_with("/var/folders/")
    {
        return Some("system path /var/ (only /var/tmp allowed)".to_string());
    }
    let comps: Vec<String> = canonical
        .components()
        .filter_map(|c| match c {
            Component::Normal(os) => Some(os.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    for comp in &comps {
        if [
            ".ssh",
            ".gnupg",
            ".aws",
            ".azure",
            ".config",
            ".cargo",
            ".docker",
            ".kube",
            ".password-store",
            "vault",
            "keyrings",
        ]
        .contains(&comp.as_str())
        {
            return Some(format!("sensitive directory component {comp}"));
        }
    }
    if let Some(name) = comps.last() {
        if name.starts_with(".env")
            || name.contains("credential")
            || name.contains("secret")
            || name.contains("token")
            || name.contains("password")
            || name.ends_with(".key")
            || name.ends_with(".pem")
            || name.ends_with(".kdbx")
            || name.ends_with(".p12")
            || name.starts_with("id_rsa")
            || name.starts_with("id_ed25519")
        {
            return Some(format!("sensitive file name {name}"));
        }
    }
    None
}

fn allowed_dirs(args: &Value) -> Result<Option<Vec<PathBuf>>, String> {
    if let Ok(env) = std::env::var("GOV_MCP_DUCKDB_ALLOWED_DIRS") {
        let dirs: Vec<PathBuf> = env
            .split(':')
            .map(|d| d.trim())
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .collect();
        if !dirs.is_empty() {
            return Ok(Some(canonical_dirs(dirs)?));
        }
    }
    let arg = args
        .get("allowed_dir")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if arg.is_empty() {
        return Ok(None);
    }
    Ok(Some(canonical_dirs(vec![PathBuf::from(arg)])?))
}

fn canonical_dirs(dirs: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for d in dirs {
        let canon = d
            .canonicalize()
            .map_err(|e| format!("allowed_dir {} is not accessible: {e}", d.display()))?;
        if !canon.is_dir() {
            return Err(format!(
                "allowed_dir {} is not a directory",
                canon.display()
            ));
        }
        if let Some(reason) = sensitive_reason(&canon) {
            return Err(format!(
                "allowed_dir {} rejected: {reason}",
                canon.display()
            ));
        }
        out.push(canon);
    }
    Ok(out)
}

/// Validate one explicit file path; returns canonical path.
fn validate_file_path(raw: &str, allowed: &Option<Vec<PathBuf>>) -> Result<PathBuf, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("file path is empty".to_string());
    }
    if is_url(raw) {
        return Err(format!(
            "remote URLs are not allowed in DuckDB queries: {raw} / 不允許遠端 URL，請先下載到本機指定目錄"
        ));
    }
    if raw.contains('*') || raw.contains('?') || raw.contains('[') || raw.contains('{') {
        return Err(format!(
            "glob patterns are not allowed; give an explicit file path: {raw}"
        ));
    }
    if raw.starts_with('~') {
        return Err(
            "~ expansion is not allowed; give an explicit absolute or relative path".to_string(),
        );
    }
    if data_extension(raw).is_none() {
        return Err(format!(
            "unsupported file extension (allowed: csv/tsv/parquet/json/ndjson/jsonl, optional .gz/.zst): {raw}"
        ));
    }
    let path = PathBuf::from(raw);
    let canon = path
        .canonicalize()
        .map_err(|_| format!("file not found or not accessible: {raw}"))?;
    if !canon.is_file() {
        return Err(format!("not a regular file: {}", canon.display()));
    }
    if let Some(reason) = sensitive_reason(&canon) {
        return Err(format!(
            "path {} rejected: {reason} / 敏感路徑拒絕",
            canon.display()
        ));
    }
    if let Some(dirs) = allowed {
        if !dirs.iter().any(|d| canon.starts_with(d)) {
            return Err(format!(
                "path {} is outside the allowed director{} ({}) / 路徑不在指定目錄內",
                canon.display(),
                if dirs.len() == 1 { "y" } else { "ies" },
                dirs.iter()
                    .map(|d| d.display().to_string())
                    .collect::<Vec<_>>()
                    .join(":")
            ));
        }
    }
    Ok(canon)
}

// ---------------------------------------------------------------------------
// DuckDB 執行 / Execution
// ---------------------------------------------------------------------------

fn open_connection(file_dirs: &[PathBuf]) -> Result<duckdb::Connection, String> {
    let mut config = duckdb::Config::default()
        .enable_autoload_extension(false)
        .map_err(|e| e.to_string())?
        .enable_external_access(!file_dirs.is_empty())
        .map_err(|e| e.to_string())?
        .max_memory("512MB")
        .map_err(|e| e.to_string())?
        .threads(4)
        .map_err(|e| e.to_string())?;
    config = config
        .with("allow_community_extensions", "false")
        .map_err(|e| e.to_string())?;
    if !file_dirs.is_empty() {
        let list = format!(
            "[{}]",
            file_dirs
                .iter()
                .map(|d| format!("'{}'", d.to_string_lossy().replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(", ")
        );
        // Defense in depth: if this DuckDB build rejects the setting,
        // our own canonical-path validation above still applies.
        if let Ok(c) = config.with("allowed_directories", &list) {
            config = c;
        } else {
            // Rebuild without it (Config is consumed by with()).
            config = duckdb::Config::default()
                .enable_autoload_extension(false)
                .map_err(|e| e.to_string())?
                .enable_external_access(true)
                .map_err(|e| e.to_string())?
                .max_memory("512MB")
                .map_err(|e| e.to_string())?
                .threads(4)
                .map_err(|e| e.to_string())?
                .with("allow_community_extensions", "false")
                .map_err(|e| e.to_string())?;
        }
    }
    let config = config
        .with("lock_configuration", "true")
        .map_err(|e| e.to_string())?;
    duckdb::Connection::open_in_memory_with_flags(config).map_err(|e| e.to_string())
}

fn json_param(v: &Value) -> Result<duckdb::types::Value, String> {
    use duckdb::types::Value as Dv;
    Ok(match v {
        Value::Null => Dv::Null,
        Value::Bool(b) => Dv::Boolean(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Dv::BigInt(i)
            } else if let Some(u) = n.as_u64() {
                Dv::UBigInt(u)
            } else if let Some(f) = n.as_f64() {
                Dv::Double(f)
            } else {
                return Err(format!("unsupported number parameter: {n}"));
            }
        }
        Value::String(s) => Dv::Text(s.clone()),
        _ => {
            return Err(
                "params items must be null/boolean/number/string (no objects/arrays)".to_string(),
            )
        }
    })
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Howard Hinnant's algorithm, days since 1970-01-01.
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn format_timestamp(unit: &duckdb::types::TimeUnit, v: i64) -> String {
    use duckdb::types::TimeUnit::*;
    let (secs, nanos): (i64, i64) = match unit {
        Second => (v, 0),
        Millisecond => (v.div_euclid(1_000), v.rem_euclid(1_000) * 1_000_000),
        Microsecond => (v.div_euclid(1_000_000), v.rem_euclid(1_000_000) * 1_000),
        Nanosecond => (v.div_euclid(1_000_000_000), v.rem_euclid(1_000_000_000)),
    };
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let base = format!(
        "{} {:02}:{:02}:{:02}",
        format_date(days),
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    );
    if nanos == 0 {
        base
    } else {
        let frac = format!("{nanos:09}");
        format!("{base}.{}", frac.trim_end_matches('0'))
    }
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(T[(b[0] >> 2) as usize] as char);
        out.push(T[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            T[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[(b[2] & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn duck_value_to_json(v: &duckdb::types::Value) -> Value {
    use duckdb::types::Value as Dv;
    match v {
        Dv::Null => Value::Null,
        Dv::Boolean(b) => json!(b),
        Dv::TinyInt(i) => json!(i),
        Dv::SmallInt(i) => json!(i),
        Dv::Int(i) => json!(i),
        Dv::BigInt(i) => json!(i),
        Dv::UTinyInt(i) => json!(i),
        Dv::USmallInt(i) => json!(i),
        Dv::UInt(i) => json!(i),
        Dv::UBigInt(i) => {
            if *i <= i64::MAX as u64 {
                json!(*i as i64)
            } else {
                json!(i.to_string())
            }
        }
        Dv::HugeInt(i) => {
            if *i >= i64::MIN as i128 && *i <= i64::MAX as i128 {
                json!(*i as i64)
            } else {
                json!(i.to_string())
            }
        }
        Dv::UHugeInt(i) => json!(i.to_string()),
        Dv::Float(f) => {
            if f.is_finite() {
                json!(*f as f64)
            } else {
                json!(f.to_string())
            }
        }
        Dv::Double(f) => {
            if f.is_finite() {
                json!(f)
            } else {
                json!(f.to_string())
            }
        }
        Dv::Decimal(d) => json!(d.to_string()),
        Dv::Text(s) | Dv::Enum(s) => json!(s),
        Dv::Blob(b) | Dv::Geometry(b) => {
            let cap = 65_536usize;
            if b.len() <= cap {
                json!({"blob_base64": base64_encode(b), "bytes": b.len()})
            } else {
                json!({"blob_base64": base64_encode(&b[..cap]), "bytes": b.len(), "truncated": true})
            }
        }
        Dv::Date32(days) => json!(format_date(*days as i64)),
        Dv::Timestamp(unit, val) => json!(format_timestamp(unit, *val)),
        Dv::Time64(unit, val) => {
            use duckdb::types::TimeUnit::*;
            let nanos: i64 = match unit {
                Second => val * 1_000_000_000,
                Millisecond => val * 1_000_000,
                Microsecond => val * 1_000,
                Nanosecond => *val,
            };
            let secs = nanos.div_euclid(1_000_000_000);
            let frac = nanos.rem_euclid(1_000_000_000);
            let base = format!(
                "{:02}:{:02}:{:02}",
                secs / 3600,
                (secs % 3600) / 60,
                secs % 60
            );
            if frac == 0 {
                json!(base)
            } else {
                json!(format!(
                    "{base}.{}",
                    format!("{frac:09}").trim_end_matches('0')
                ))
            }
        }
        Dv::Interval { months, days, nanos } => {
            json!({"months": months, "days": days, "nanos": nanos})
        }
        Dv::List(items) | Dv::Array(items) => {
            Value::Array(items.iter().map(duck_value_to_json).collect())
        }
        Dv::Struct(map) => {
            let mut obj = Map::new();
            for (k, val) in map.iter() {
                obj.insert(k.clone(), duck_value_to_json(val));
            }
            Value::Object(obj)
        }
        Dv::Map(map) => Value::Array(
            map.iter()
                .map(|(k, val)| json!({"key": duck_value_to_json(k), "value": duck_value_to_json(val)}))
                .collect(),
        ),
        Dv::Union(inner) => duck_value_to_json(inner),
        _ => json!(format!("{v:?}")),
    }
}

struct QueryOutcome {
    columns: Vec<String>,
    rows: Vec<Value>,
    truncated: bool,
}

fn run_query(
    sql: &str,
    params: Vec<duckdb::types::Value>,
    file_dirs: &[PathBuf],
    max_rows: usize,
    timeout_secs: u64,
) -> Result<QueryOutcome, String> {
    let conn = open_connection(file_dirs)?;
    // Bound output rows in SQL as well as in fetching.
    let wrapped = format!("SELECT * FROM ({sql}) LIMIT {}", max_rows + 1);
    let interrupt = conn.interrupt_handle();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if done_rx
            .recv_timeout(std::time::Duration::from_secs(timeout_secs))
            .is_err()
        {
            interrupt.interrupt();
        }
    });
    let result = (|| -> Result<QueryOutcome, String> {
        let mut stmt = conn
            .prepare(&wrapped)
            .map_err(|e| format!("DuckDB prepare failed: {e}"))?;
        let col_count = stmt.column_count();
        let mut rows = stmt
            .query(duckdb::params_from_iter(params))
            .map_err(|e| format!("DuckDB query failed: {e}"))?;
        let mut out_rows: Vec<Value> = Vec::new();
        let mut truncated = false;
        loop {
            match rows.next() {
                Ok(Some(row)) => {
                    if out_rows.len() >= max_rows {
                        truncated = true;
                        break;
                    }
                    let mut obj = Map::new();
                    // Column names are only available after stepping;
                    // collect values first, name them after drop(rows).
                    let mut vals = Vec::with_capacity(col_count);
                    for idx in 0..col_count {
                        let v: duckdb::types::Value = row
                            .get(idx)
                            .map_err(|e| format!("DuckDB value read failed: {e}"))?;
                        vals.push(duck_value_to_json(&v));
                    }
                    obj.insert("__vals".to_string(), Value::Array(vals));
                    out_rows.push(Value::Object(obj));
                }
                Ok(None) => break,
                Err(e) => return Err(format!("DuckDB query failed: {e}")),
            }
        }
        drop(rows);
        let columns = stmt.column_names();
        let named: Vec<Value> = out_rows
            .into_iter()
            .map(|r| {
                let vals = r["__vals"].as_array().cloned().unwrap_or_default();
                let mut obj = Map::new();
                for (i, val) in vals.into_iter().enumerate() {
                    let name = columns
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| format!("col_{i}"));
                    // Duplicate column names: suffix later occurrences.
                    let mut key = name.clone();
                    let mut n = 2;
                    while obj.contains_key(&key) {
                        key = format!("{name}_{n}");
                        n += 1;
                    }
                    obj.insert(key, val);
                }
                Value::Object(obj)
            })
            .collect();
        Ok(QueryOutcome {
            columns,
            rows: named,
            truncated,
        })
    })();
    let _ = done_tx.send(());
    let _ = watchdog.join();
    result
}

fn max_rows_arg(args: &Value) -> usize {
    let v = args
        .get("max_rows")
        .or_else(|| args.get("limit"))
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        })
        .unwrap_or(DEFAULT_MAX_ROWS);
    v.clamp(1, HARD_MAX_ROWS) as usize
}

fn timeout_arg(args: &Value) -> u64 {
    let env_v = std::env::var("GOV_MCP_DUCKDB_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let arg_v = args.get("timeout_secs").and_then(|v| {
        v.as_u64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    });
    arg_v.or(env_v).unwrap_or(30).clamp(1, 120)
}

// ---------------------------------------------------------------------------
// MCP 工具 / Tools
// ---------------------------------------------------------------------------

pub fn duckdb_query(args: &Value) -> Result<Value, String> {
    let sql_raw = args.get("sql").and_then(|v| v.as_str()).unwrap_or("");
    let (sql, literals) = validate_sql(sql_raw)?;
    let allowed = allowed_dirs(args)?;

    let params_json: Vec<Value> = match args.get("params") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) => a.clone(),
        Some(_) => return Err("params must be an array".to_string()),
    };
    if params_json.len() > MAX_PARAMS {
        return Err(format!("too many params (max {MAX_PARAMS})"));
    }
    let masked = mask_sql(&sql)?;
    let placeholders = masked.code.matches('?').count();
    if placeholders != params_json.len() {
        return Err(format!(
            "placeholder count ({placeholders}) does not match params length ({})",
            params_json.len()
        ));
    }

    // Validate every path-like literal / string param before opening DuckDB.
    let mut files: Vec<PathBuf> = Vec::new();
    for lit in &literals {
        if is_url(lit) {
            return Err(format!(
                "remote URLs are not allowed in DuckDB queries: {lit} / 不允許遠端 URL"
            ));
        }
        if looks_like_path(lit) {
            files.push(validate_file_path(lit, &allowed)?);
        }
    }
    for p in &params_json {
        if let Value::String(s) = p {
            if is_url(s) {
                return Err(format!("remote URLs are not allowed in DuckDB params: {s}"));
            }
            if looks_like_path(s) {
                files.push(validate_file_path(s, &allowed)?);
            }
        }
    }
    let mut file_dirs: Vec<PathBuf> = Vec::new();
    if let Some(dirs) = &allowed {
        file_dirs.extend(dirs.iter().cloned());
    }
    for f in &files {
        if let Some(parent) = f.parent() {
            let parent = parent.to_path_buf();
            if !file_dirs.contains(&parent) {
                file_dirs.push(parent);
            }
        }
    }
    // No validated file and no allowed dir => external access stays off.
    if files.is_empty() {
        file_dirs.clear();
    }

    let params: Vec<duckdb::types::Value> = params_json
        .iter()
        .map(json_param)
        .collect::<Result<_, _>>()?;
    let max_rows = max_rows_arg(args);
    let outcome = run_query(&sql, params, &file_dirs, max_rows, timeout_arg(args))?;
    Ok(json!({
        "engine": "duckdb (bundled, in-memory, read-only)",
        "columns": outcome.columns,
        "row_count": outcome.rows.len(),
        "max_rows": max_rows,
        "truncated": outcome.truncated,
        "files": files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>(),
        "rows": outcome.rows,
        "note_zh": "唯讀查詢：僅 SELECT/WITH；truncated=true 表示超過 max_rows，請加 WHERE/LIMIT 或提高 max_rows（上限 1000）。",
        "note_en": "Read-only SELECT/WITH only; truncated=true means more rows exist beyond max_rows (hard cap 1000).",
    }))
}

pub fn duckdb_describe_file(args: &Value) -> Result<Value, String> {
    let raw = args
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if raw.is_empty() {
        return Err("path is required / path 為必填".to_string());
    }
    let allowed = allowed_dirs(args)?;
    let canon = validate_file_path(raw, &allowed)?;
    let ext = data_extension(raw).unwrap_or_default();
    let reader = match ext.as_str() {
        "parquet" => "read_parquet",
        "json" | "ndjson" | "jsonl" => "read_json_auto",
        _ => "read_csv_auto",
    };
    let path_str = canon.to_string_lossy().to_string();
    let file_dirs = canon
        .parent()
        .map(|p| vec![p.to_path_buf()])
        .unwrap_or_default();
    let describe_sql = format!("SELECT * FROM {reader}(?) LIMIT 0");
    // DESCRIBE is banned for user SQL; internally we get column names/types
    // via a zero-row select plus a count, both parameterised.
    let schema = run_query(
        &describe_sql,
        vec![duckdb::types::Value::Text(path_str.clone())],
        &file_dirs,
        1,
        timeout_arg(args),
    )?;
    let count = run_query(
        &format!("SELECT count(*) AS row_count FROM {reader}(?)"),
        vec![duckdb::types::Value::Text(path_str.clone())],
        &file_dirs,
        1,
        timeout_arg(args),
    )?;
    let preview_rows = args
        .get("preview_rows")
        .and_then(|v| v.as_i64())
        .unwrap_or(5)
        .clamp(0, 50) as usize;
    let preview = if preview_rows > 0 {
        run_query(
            &format!("SELECT * FROM {reader}(?)"),
            vec![duckdb::types::Value::Text(path_str.clone())],
            &file_dirs,
            preview_rows,
            timeout_arg(args),
        )?
        .rows
    } else {
        Vec::new()
    };
    let size = std::fs::metadata(&canon).map(|m| m.len()).unwrap_or(0);
    Ok(json!({
        "engine": "duckdb (bundled, in-memory, read-only)",
        "path": path_str,
        "format": ext,
        "size_bytes": size,
        "columns": schema.columns,
        "row_count": count.rows.first().and_then(|r| r.get("row_count")).cloned().unwrap_or(Value::Null),
        "preview_rows": preview,
        "note_zh": "唯讀描述本機檔案；接著可用 duckdb_query 以 read_csv_auto/read_parquet/read_json_auto 查詢同一路徑。",
        "note_en": "Read-only file description; query the same path next with duckdb_query.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_csv(name: &str, content: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gov-mcp-duckdb-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn allowlist_select_with_only() {
        assert!(validate_sql("SELECT 1").is_ok());
        assert!(validate_sql("WITH t AS (SELECT 1 AS x) SELECT * FROM t").is_ok());
        assert!(validate_sql("select 'a; DROP TABLE t'").is_ok()); // in string
        for bad in [
            "INSERT INTO t VALUES (1)",
            "UPDATE t SET x=1",
            "DELETE FROM t",
            "DROP TABLE t",
            "CREATE TABLE t AS SELECT 1",
            "ATTACH 'x.db'",
            "COPY t TO 'x.csv'",
            "LOAD httpfs",
            "INSTALL httpfs",
            "PRAGMA database_list",
            "SELECT 1; SELECT 2",
            "WITH t AS (DELETE FROM x RETURNING *) SELECT * FROM t",
            "SELECT * INTO t FROM x",
            "EXPORT DATABASE 'dir'",
            "SELECT read_text('/etc/passwd')",
            "SELECT * FROM glob('/tmp/*')",
            "SELECT getenv('HOME')",
            "SELECT * FROM read_csv(x)",
            "DESCRIBE SELECT 1",
        ] {
            assert!(validate_sql(bad).is_err(), "should reject: {bad}");
        }
    }

    #[test]
    fn query_literal_and_params() {
        let r = duckdb_query(&json!({
            "sql": "SELECT ?::INTEGER + ?::INTEGER AS total, '桃園' AS city",
            "params": [40, 2]
        }))
        .unwrap();
        assert_eq!(r["rows"][0]["total"], 42);
        assert_eq!(r["rows"][0]["city"], "桃園");
        assert_eq!(r["truncated"], false);
    }

    #[test]
    fn query_csv_file_and_row_cap() {
        let path = temp_csv(
            "stations.csv",
            "county,level\n桃園市,12.5\n新北市,9.0\n桃園市,20.0\n",
        );
        let sql = format!(
            "SELECT county, avg(level) AS avg_level FROM read_csv_auto('{}') GROUP BY county ORDER BY county",
            path.display()
        );
        let r = duckdb_query(&json!({"sql": sql})).unwrap();
        assert_eq!(r["row_count"], 2);
        let capped = duckdb_query(&json!({
            "sql": "SELECT * FROM range(100) AS t(n)",
            "max_rows": 5
        }))
        .unwrap();
        assert_eq!(capped["row_count"], 5);
        assert_eq!(capped["truncated"], true);
    }

    #[test]
    fn query_json_file() {
        let path = temp_csv(
            "data.json",
            "[{\"county\":\"桃園市\",\"n\":3},{\"county\":\"新北市\",\"n\":5}]",
        );
        let r = duckdb_query(&json!({
            "sql": format!("SELECT sum(n) AS total FROM read_json_auto('{}')", path.display())
        }))
        .unwrap();
        assert_eq!(r["rows"][0]["total"], 8);
    }

    #[test]
    fn path_restrictions() {
        // sensitive / system / url / glob
        assert!(duckdb_query(&json!({
            "sql": "SELECT * FROM read_csv_auto('/etc/passwd.csv')"
        }))
        .is_err());
        assert!(duckdb_query(&json!({
            "sql": "SELECT * FROM read_csv_auto('https://example.com/x.csv')"
        }))
        .is_err());
        assert!(duckdb_query(&json!({
            "sql": "SELECT * FROM read_csv_auto('/tmp/*.csv')"
        }))
        .is_err());
        // allowed_dir enforcement
        let path = temp_csv("allowed.csv", "a\n1\n");
        let other = std::env::temp_dir();
        let err = duckdb_query(&json!({
            "sql": format!("SELECT * FROM read_csv_auto('{}')", path.display()),
            "allowed_dir": other.join("gov-mcp-duckdb-test-nonexistent-dir").to_string_lossy()
        }));
        assert!(err.is_err());
        let ok = duckdb_query(&json!({
            "sql": format!("SELECT * FROM read_csv_auto('{}')", path.display()),
            "allowed_dir": path.parent().unwrap().to_string_lossy()
        }))
        .unwrap();
        assert_eq!(ok["rows"][0]["a"], 1);
    }

    #[test]
    fn describe_file_csv() {
        let path = temp_csv("desc.csv", "county,n\n桃園市,3\n新北市,5\n");
        let r = duckdb_describe_file(&json!({"path": path.to_string_lossy()})).unwrap();
        assert_eq!(r["columns"], json!(["county", "n"]));
        assert_eq!(r["row_count"], 2);
        assert_eq!(r["preview_rows"][0]["county"], "桃園市");
        assert!(duckdb_describe_file(&json!({"path": "/etc/hosts.csv"})).is_err());
    }

    #[test]
    fn placeholder_mismatch_rejected() {
        assert!(duckdb_query(&json!({"sql": "SELECT ?", "params": []})).is_err());
        assert!(duckdb_query(&json!({"sql": "SELECT 1", "params": [1]})).is_err());
    }
    #[test]
    fn query_parquet_and_ndjson_files() {
        // Generate a Parquet file with DuckDB itself (test-only write via
        // a direct connection; the MCP tool stays read-only).
        let dir = std::env::temp_dir().join(format!("gov-mcp-duckdb-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let parquet = dir.join("rain.parquet");
        let conn = duckdb::Connection::open_in_memory().unwrap();
        conn.execute_batch(&format!(
            "CREATE TABLE rain AS SELECT * FROM (VALUES ('桃園市', 12.5), ('新北市', 9.0)) t(county, mm); COPY rain TO '{}' (FORMAT PARQUET);",
            parquet.display()
        ))
        .unwrap();
        drop(conn);
        let r = duckdb_query(&json!({
            "sql": format!(
                "SELECT county, mm FROM read_parquet('{}') ORDER BY mm DESC",
                parquet.display()
            )
        }))
        .unwrap();
        assert_eq!(r["rows"][0]["county"], "桃園市");
        let d = duckdb_describe_file(&json!({"path": parquet.to_string_lossy()})).unwrap();
        assert_eq!(d["row_count"], 2);

        let ndjson = temp_csv(
            "alerts.ndjson",
            "{\"county\":\"桃園市\",\"n\":1}\n{\"county\":\"桃園市\",\"n\":2}\n",
        );
        let r = duckdb_query(&json!({
            "sql": format!("SELECT sum(n) AS total FROM read_json_auto('{}')", ndjson.display())
        }))
        .unwrap();
        assert_eq!(r["rows"][0]["total"], 3);
    }
}
