# Changelog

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
