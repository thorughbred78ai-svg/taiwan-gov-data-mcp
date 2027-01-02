# Benchmark / 效能實測

Measured 2026-12-31 (Asia/Taipei) on the maintainer's Omarchy desktop
(Lenovo T14s, i7-10810U, 31 GB RAM), sequential low-parallel runs,
CPU package temperature 82°C at start (other load) falling to 62°C,
below the 90°C limit. Warm service only; cold-start/socket-activation
latency was not measured and is cannot_judge. Localhost numbers do
not represent network, upstream-API, or AI-inference latency.

| Metric | Result |
|---|---|
| Binary size | 58.72 MB (stripped; includes DuckDB) |
| HTTP homepage | N/A — MCP stdio server, no web UI; latency cannot_judge from this run |

Method: `curl` timing of `GET /` x7 sequentially (median reported),
release binary file size, `/proc/<pid>/status` VmRSS. Re-run locally
before citing; numbers vary by machine and load. 實測日期與方法如上，
本機暖機數字不代表網路或上游 API 延遲，未測項目標 cannot_judge。


## hh-benchmark-v1 record

Benchmark evidence above; real-world accuracy cannot_judge unless stated otherwise. Rerun on model changes.
