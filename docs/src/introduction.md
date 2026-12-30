# Taiwan Gov Data MCP

台灣政府開放資料 MCP Server（stdio、newline-delimited JSON-RPC 2.0）：
把本機台灣水資源/民生套件 API 與中央機關公開 API 包成 33 個 MCP tools
（32 唯讀＋1 寫入需確認），含 DuckDB 唯讀 SQL 查本機 CSV/Parquet/JSON，
供 Claude Desktop、Cursor、VS Code 等 MCP host 呼叫。

Taiwan Gov Data MCP server (stdio JSON-RPC 2.0): 33 MCP tools wrapping
local Taiwan open-data packages and keyless central-agency APIs, incl.
read-only DuckDB SQL over local CSV/Parquet/JSON.

Creator: HHHuang. License: MIT. 非官方整合工具；無法判讀 (cannot-judge)
不代表安全，正式資訊以各主管機關公告為準。Cannot-judge never means
safe; official agency notices prevail.

This mdBook site is the overview; the detailed reference docs live in
`docs/*.md` in the repository and remain the source of truth.
