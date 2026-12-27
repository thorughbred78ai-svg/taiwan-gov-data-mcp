# 資安政策 / Security Policy

## 繁體中文
- 本專案為非官方開源工具（MIT，creator HHHuang），不代表任何政府機關。
- 支援版本：僅最新 Release / `main` 分支。
- 漏洞回報：一般問題請開 GitHub Issues；敏感漏洞請用 GitHub Security Advisories 私下回報（repo 的 Security 分頁），勿公開貼出可利用細節。
- **請勿在 Issue、PR 或截圖中貼上 API key、token、密碼或個人資料。**
- DuckDB SQL 工具為唯讀白名單（SELECT/WITH、本機檔案路徑限制、參數化、列數/逾時上限）；部署時建議設 `GOV_MCP_DUCKDB_ALLOWED_DIRS` 鎖定可讀目錄。
- 本機服務預設綁定 `127.0.0.1`、無登入；對外部署前請自行加反向代理、驗證與權限評估。

## English
- Unofficial open-source tool (MIT, creator HHHuang); not affiliated with any government agency.
- Supported: latest Release / `main` branch only.
- Report general issues via GitHub Issues; report sensitive vulnerabilities privately via GitHub Security Advisories (Security tab). Do not post exploit details publicly.
- **Never paste API keys, tokens, passwords, or personal data in issues, PRs, or screenshots.**
- DuckDB SQL tools are read-only allowlisted (SELECT/WITH, local-file path restrictions, bound params, row/time caps); set `GOV_MCP_DUCKDB_ALLOWED_DIRS` to lock readable directories when deploying.
- Local service binds `127.0.0.1` with no login by default; add reverse proxy, authentication, and permission review before external deployment.
