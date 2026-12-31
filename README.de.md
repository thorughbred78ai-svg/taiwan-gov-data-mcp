# Taiwan Gov Data MCP — Deutsch

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> Erweiterte Zusammenfassung. Die README auf traditionellem Chinesisch / Englisch ist die vollständige Referenz.

![Screenshot](docs/screenshot.png)

## Überblick

MCP-Werkzeuge für offene Regierungsdaten Taiwans für KI-Agenten.

Creator: HHHuang · License: MIT · Rust

## Hauptfunktionen

- 41 MCP tools over stdio JSON-RPC
- Read-only DuckDB SQL for local CSV/Parquet/JSON
- Collector evidence, datum, unit and quality metadata

## Statische gehostete Demo

[Statische gehostete Demo](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-data-mcp) — Synthetische Beispielausgabe und Screenshot ansehen. Kein Backend und keine Live-Daten sind verbunden.

## Lokal ausführen

```sh
git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp
cd taiwan-gov-data-mcp
cargo build --release
# stdio MCP (no web UI)
```

## Sicherheit und Grenzen

- Bindet standardmäßig an 127.0.0.1. Vor externer Bereitstellung Authentifizierung, TLS und Rechteprüfung erforderlich.
- Keine vertraulichen oder personenbezogenen Daten eingeben.
- cannot_judge bedeutet nicht sicher. Professionelle / menschliche Endentscheidung ist erforderlich.

## Links

- [Demo guide](docs/DEMO.md)
- [API](docs/API.md)
- [Security](SECURITY.md)
- [Showcase](https://thorughbred78ai-svg.github.io/)
