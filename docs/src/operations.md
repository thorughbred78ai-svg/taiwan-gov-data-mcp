# Operations / 營運

- Build: `cargo build --release`; point the MCP host at
  `target/release/taiwan-gov-data-mcp` (see README host examples).
- Requires system `curl`. No port is bound; nothing to socket-activate.
- Docs: `mdbook build` (book.toml at repo root, sources in `docs/src/`).

建置後把 MCP host 指向 release binary；需系統 curl；不綁埠。
