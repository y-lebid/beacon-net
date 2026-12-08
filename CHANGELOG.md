# Changelog

## Unreleased — 2.1.0

See the [v2.1.0 release notes](docs/releases/v2.1.0.md) for the TUI details, design decisions, and upgrade guidance.

### Added
- Cross-platform non-blocking terminal `KeyReader` (`msvcrt` on Windows, `termios`/`select` on POSIX) for instant keyboard handling (#1).
- Interactive Rich TUI views (`Live Radar`, `History DB`, `Whitelist`), roast-level filtering, live search, and inline `Socket Inspector` panel (#1).

## 2.0.0 — Stable Release

Beacon 2.0.0 finalizes the v2 release with both the terminal CLI and local web dashboard:

- Hardened the local web server with `TrustedHostMiddleware`, bounded WebSocket clients (`MAX_CLIENTS = 32`), and input length limits.
- Unified whitelist and database path handling across CLI and web via `beacon.config` and `beacon.database`.
- Added strict positive finite interval validation and an internal PTR resolver flag for frozen/CLI builds.
- Added `scripts/build_cli_dist.py` to package the terminal-only PyPI distribution separately from `[web]` extras.
- Added SVG favicon, optimized mascot avatar assets, and responsive UI refinements.

## 2.0.0rc1 — Release Candidate 1

This pre-release brings the Beacon 2.0 dashboard and monitoring updates together:

- Added a local live web dashboard with WebSocket telemetry, pause/resume, history, and whitelist controls.
- Unified terminal and web scans through the shared network monitor and roast classification.
- Added bounded background reverse-DNS lookups and best-effort provider labels for Google, Cloudflare, Discord, and Microsoft.
- Added a connection details panel with executable path, local ports, first-seen history, IP copy, and external WHOIS/RDAP lookup.
- Added authenticated local API routes for history and whitelist actions.
- Added experimental status pages behind `BEACON_STATUS_BETA=1`; disabled by default.
- Updated package metadata and release workflow for the `2.0.0rc1` pre-release.
- Added English and Ukrainian user documentation.

See [README.md](README.md) and [README.uk.md](README.uk.md) for setup, usage, and data handling.
