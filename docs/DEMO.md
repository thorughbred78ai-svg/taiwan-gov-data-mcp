# Demo / 示範

![Screenshot](screenshot.png)

## What to try / 試什麼

MCP tools for Taiwan government open data (stdio, no web UI) / 政府開放資料 MCP 工具（stdio，無 Web UI）.

## Run locally / 本機執行

```sh
cargo run --release   # stdio MCP server; connect an MCP client, there is no web UI
```

This project is an MCP server, not a website: connect an MCP client over stdio and call its tools. The screenshot shows the tool list.

本專案是 MCP server、不是網站：以 stdio 連接 MCP client 後呼叫工具；截圖為工具清單。

## Honest status / 誠實狀態

- **Static hosted demo:** linked below (screenshot + synthetic sample, no backend/live data). Full trial is local.
  靜態託管 demo：見下方連結（截圖＋合成範例，無後端／即時資料）；完整試用為本機執行。
- Example inputs are **synthetic**. Do not paste confidential or personal data.
  範例輸入為合成資料，勿貼上機密或個資。
- `cannot_judge` means the input/data is insufficient — **it does not mean safe**.
  `cannot_judge` 表示輸入或資料不足，**不代表安全**。
- Output is decision support only and needs professional/human final judgment; it is not an official warning, order, or certification.
  輸出僅供決策支援，須經專業／人工最終判斷；不是官方警戒、命令或認證。
- Most services bind `127.0.0.1` with no login. Add authentication and a permission review before any external deployment.
  多數服務僅綁 `127.0.0.1` 且無登入；對外部署前須加認證與權限審查。

<!-- hh-static-demo-v1 -->
## Static hosted demo / 靜態託管 demo

https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-data-mcp

Screenshot and synthetic sample output only; no backend, live data, login, or submission. Full function requires local run. `cannot_judge` never means safe.

僅截圖與合成範例輸出；無後端、即時資料、登入或代送。完整功能須本機執行。`cannot_judge` 不代表安全。
