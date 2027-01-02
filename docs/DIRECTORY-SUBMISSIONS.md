# MCP directory submissions — status and prepared data

Checked 2027-01-02. Prepared data only where noted: **nothing below is
claimed as listed unless marked verified.**

## Verified listed / indexed

| Directory | Status | Evidence |
|---|---|---|
| Official MCP Registry | Active, v1.1.0 | `io.github.thorughbred78ai-svg/taiwan-gov-data-mcp` (published 2026-12-27) |
| crates.io | Published v1.1.0 | `cargo install taiwan-gov-data-mcp` |
| Glama | Auto-indexed page exists (stale "33 tools" copy) | https://glama.ai/mcp/servers/thorughbred78ai-svg/taiwan-gov-data-mcp |
| Serverdex / run.zero / Datacensus | Auto-indexed from the official registry | Registry-derived listings, no manual submission |
| awesome-taiwan-mcp | PR open, awaiting maintainer | ycsmiley/awesome-taiwan-mcp#3 — do not chase |

## Not found in search (2027-01-02) — prepared, needs Frank login

Web search found no Smithery or mcp.so listing for this server
(search-index absence is `cannot_judge`, not proof of absence).
Both require signing in with an account, so no submission was made.
Frank steps when ready:

1. Smithery: sign in at smithery.ai with GitHub, choose "Add server",
   submit repository `https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp`
   with the metadata below; this is a local stdio server (no hosted URL).
2. mcp.so: sign in, use its submit form with the same metadata.

## Submission metadata (copy-paste)

- Name: Taiwan Gov Data MCP
- Registry name: `io.github.thorughbred78ai-svg/taiwan-gov-data-mcp`
- Repository: https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp
- License: MIT · Creator: HHHuang · Language: Rust · Transport: stdio
- Install: `cargo install taiwan-gov-data-mcp` or build from source
- Description (EN): 41 MCP tools for Taiwan government open data — water
  levels, outages, buses, bikes, debris-flow alerts, groundwater,
  reservoirs, NCDR alerts, WRA IoW stations, NLSC geocoding, data.gov.tw
  metadata, CWA/MOENV (own key), plus read-only DuckDB SQL over local
  CSV/Parquet/JSON. Local-first, 38/41 tools read-only, write tool gated
  by explicit confirmation. `cannot_judge` never means safe.
- Tags: taiwan, open-data, government, gis, water, transport, duckdb, rust

## Deliberately not done

- Canonical awesome-mcp-servers / glama backlink: pending Frank decision.
- No hosted/remote endpoint is offered; do not submit one.
