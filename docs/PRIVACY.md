# 隱私說明 / Privacy

## 繁體中文
- 本工具**不蒐集、不上傳**使用者資料，無追蹤、無分析 SDK。
- API key / token 只存本機環境變數或本機設定檔（建議權限 600），不寫入 repo、不回傳前端。
- 本機服務預設綁定 `127.0.0.1`；使用者輸入資料只存本機（若有）。
- 外部連線（依原始碼實際 endpoint 盤點）：
- `alerts.ncdr.nat.gov.tw`
- `api.nlsc.gov.tw`
- `api.telegram.org`
- `data.gov.tw`
- `data.moenv.gov.tw`
- `img.shields.io`
- `iot.wra.gov.tw`
- `modelcontextprotocol.io`
- `opendata.cwa.gov.tw`
- `www.rust-lang.org`
- DuckDB 工具只在本機唯讀查詢使用者指定的 CSV/Parquet/JSON 檔，不上傳、不寫入；路徑限制與敏感路徑拒絕見 docs/API.md。請勿查詢含個人資料的檔案後把結果貼到公開場合。
- 匯入檔案時請勿含個人資料；範例資料為合成/公開資料。重要決策請依主管機關與專業判斷。

## English
- This tool **does not collect or upload** user data; no tracking or analytics SDK.
- API keys/tokens stay in local environment variables or local config (mode 600 recommended), never in the repo or returned to the frontend.
- Local service binds `127.0.0.1` by default; user input is stored locally only (if at all).
- External connections (inventoried from actual endpoints in source):
- `alerts.ncdr.nat.gov.tw`
- `api.nlsc.gov.tw`
- `api.telegram.org`
- `data.gov.tw`
- `data.moenv.gov.tw`
- `img.shields.io`
- `iot.wra.gov.tw`
- `modelcontextprotocol.io`
- `opendata.cwa.gov.tw`
- `www.rust-lang.org`
- DuckDB tools query only user-specified local CSV/Parquet/JSON files, read-only, with no upload or writes; see docs/API.md for path restrictions.
- Do not import files containing personal data; sample data is synthetic/public. Rely on competent authorities and professional judgement for important decisions.
