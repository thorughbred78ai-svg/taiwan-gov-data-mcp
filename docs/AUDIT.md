# 依賴稽核 / Dependency Audit

日期 Date: 2026-12-27
工具 Tool: cargo-audit (RustSec)
依賴數 Dependencies: 162
已知漏洞 Vulnerabilities: 0
警告 Warnings: 1（chrono 0.4.46 unmaintained，RUSTSEC-2026-0543，DuckDB/Arrow 傳遞依賴，無修復版；非漏洞）

- 無已知漏洞 / No known vulnerabilities
- v1.1.0 新增 duckdb（bundled）依賴樹後重新稽核 / Re-audited after adding bundled DuckDB in v1.1.0; 1 unmaintained warning (chrono, transitive, no fixed upgrade), not a vulnerability.

非官方工具，結果為稽核當日 RustSec 資料庫狀態。Unofficial tool; results reflect RustSec DB on audit date.
