# Architecture / 架構

- Rust binary, MCP over stdio (newline-delimited JSON-RPC 2.0); no HTTP listener.
- Tools call sister packages on `127.0.0.1` (override with `GOV_MCP_URL_<ID>`)
  or central-agency public APIs directly; keys via environment only, never in repo.
- Upstream failure / missing key is reported explicitly as cannot-judge, never safe.

Rust 執行檔、MCP stdio 傳輸、無 HTTP 監聽；工具呼叫本機姊妹套件或中央機關
公開 API，金鑰僅經環境變數；上游失敗或缺金鑰明示 cannot-judge，絕不標示安全。
