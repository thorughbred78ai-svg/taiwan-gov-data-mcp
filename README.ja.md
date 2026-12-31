# 台湾政府オープンデータ MCP サーバー（taiwan-gov-data-mcp）

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

[繁體中文](README.md#繁體中文) | [English](README.md#english) | 日本語

本物の MCP サーバー（stdio、改行区切り JSON-RPC 2.0）です。台湾の水資源・生活関連ローカルパッケージ API と中央機関の公開 API を **33 個の MCP ツール（読み取り専用 32＋確認必須の書き込み 1）** にまとめ、ローカル CSV/Parquet/JSON に対する DuckDB 読み取り専用 SQL、resources、prompts を Claude Desktop、Cursor、VS Code などの MCP ホストから直接呼び出せます。HTTP ラッパーの説明文書ではありません。

作成者：HHHuang。ライセンス：MIT。ヘッダーロゴなし、鍵・個人情報なし。
MCP Registry 名：`io.github.thorughbred78ai-svg/taiwan-gov-data-mcp`

## クイックスタート
```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp.git
cd taiwan-gov-data-mcp
cargo build --release
```
ビルドした `target/release/taiwan-gov-data-mcp` を MCP ホスト設定に登録してください（例は README.md 参照）。プリビルドバイナリ（Linux x86_64）は Releases にあります。要件：システムの `curl`。

## 統合ソース
- ローカル姉妹パッケージ（127.0.0.1、`GOV_MCP_URL_<ID>` で上書き可）：水位警戒、停水・停電、バス、公共自転車、山坡地・土石流、地下水、オープンデータダッシュボード、水資源データ、水質／用水／浸水影響／道路安全／汚水接続など
- 中央機関公開 API（直接接続）：NCDR リアルタイム防災警報、水利署 IoW 河川・排水水位（1,712 站、実測）、NLSC 座標から鄉鎮村里検索、data.gov.tw メタデータ（以上キー不要）。CWA オープンデータは `CWA_API_KEY`、環境部 AQI は `MOENV_API_KEY` が必要で、未設定時は明確なエラーを返します

## 注意
本ツールは非公式の統合ツールです。防災、停水・停電、交通の判断は主管機関の最新公告を優先し、緊急時は 119 へ連絡してください。水位のデモ用しきい値は公式警報ではありません。「判定不能（cannot_judge）」やデータなしは安全を意味しません。プログラム／AI 出力は専門的判断を経る必要があり、行政処分や公式警報の唯一の根拠にはできません。

## 静的ホスト型デモ

https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-data-mcp

スクリーンショットと合成サンプルのみ。バックエンド／ライブデータはありません。cannot_judge は安全を意味しません。
