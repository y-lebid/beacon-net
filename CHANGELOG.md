# Changelog

## Desktop 1.0.4

- Minor polish and a small seasonal surprise.

## Desktop 1.0.3

- Upgraded Winter Mode snowfall (`desktop/ui/src/snow.rs`) to a realistic 4-layer physics engine: pre-rendered radial bokeh sprites (far mist, soft mid-air flakes, foreground optical bokeh) and rotating 6-point ice crystal dendrites, organic multi-octave wind gusts, subtle cursor air-wake interaction, HiDPI (`devicePixelRatio`) scaling, and refresh-rate-independent (`dt`) animation across 60Hz–240Hz displays.

## 2.4.1

- Unified Linux process name resolution across Rust and Python scanners: `native/rust/src/linux.rs` now reads full executable names from `/proc/<pid>/exe` (stripping ` (deleted)` and falling back to `/proc/<pid>/comm`), eliminating 15-character kernel truncation (e.g., `WebKitNetworkPr` → `WebKitNetworkProcess`).
- Unwrapped IPv4-mapped IPv6 addresses (`::ffff:x.x.x.x` → `x.x.x.x`) across Windows and macOS native Rust scanners for cross-platform consistency.
- Ported Desktop's `trust_lookup_candidates` aliases (`steamwebhelper` → `steam`, `Google Chrome Helper` → `chrome`, etc.) and identical `(process, remote_ip, remote_port)` row sorting to `NetworkMonitor` so CLI (Rust & Python) and Desktop report 100% identical rows and trust signals.

## Desktop 1.0.2

- Added background reverse-DNS PTR resolution (`dns-lookup`) and 16-provider detection (`Google`, `Steam`, `GitHub`, `Cloudflare`, `Discord`, `Microsoft`, `Amazon AWS`, `Telegram`, etc.) to Beacon Desktop — displayed in Connections, History, Search, and Inspector (localized `Provider` label across all 14 languages) for 1-to-1 data parity with Beacon CLI.
- Unified Linux process name resolution (`WebKitNetworkProcess` instead of 15-char truncated `WebKitNetworkPr`), live `whitelist.json` reload on disk changes, full SQLite baseline `first_seen` / `is_new` tracking, and shared `hostname` persistence in `history.db`.
- Added layout-independent window quit shortcuts (`Ctrl+Q`, `Super+Q` / `Cmd+Q`, `Alt+F4`) plus layout-independent `Ctrl/Cmd+K` and `Ctrl+Cmd+F` using physical `KeyboardEvent.code`.

## 2.4.0

- Fixed a critical Linux Rust scanner bug in `native/rust/src/linux.rs` where kernel `TCP_*` socket states were mapped using Windows `MIB_TCP_STATE` constants (causing active `ESTABLISHED` Linux connections to appear as `CLOSED` / `STANDBY`), and added IPv4-mapped IPv6 (`::ffff:x.x.x.x`) normalization across both Rust and Python scanners.
- Upgraded `PythonEngine` to scan TCP sockets (`kind="tcp"`) without stray UDP `NONE` entries, added a 5-second PID metadata cache (~3× faster Linux scans), and added `last_error` parity in `RustEngine`.
- Fixed TUI engine-switch race conditions with a scan generation guard, surfaced unexpected background scan errors in the error banner, and added instant live reclassification (`monitor.reclassify`) when toggling Trust (`T`) even while paused.
- Fixed multi-byte UTF-8 input in `/` search on Linux/macOS and added `Home`, `End`, and `Delete` key support in `KeyReader`.
- Redesigned the terminal TUI in the **Flagship Studio Dark** palette (aligned with Beacon Desktop v1.0), featuring a live Unicode activity sparkline (`▁▂▃▄▅▆▇█`), proportional signal distribution bar, upgraded Inspector with human-readable signal reasons, and consistent `×N` / `[Provider]` formatting across live, `--once`, and `--history` views.

## Desktop 1.0.1

- Fixed Linux TCP socket state decoding in the native Rust scanner (`native/rust/src/linux.rs`) so active Linux connections accurately report `ESTABLISHED` (`UNKNOWN` / `LOCKED` / `PORT-DRIFT`) instead of `CLOSED` / `STANDBY`, and unwrapped IPv4-mapped IPv6 addresses (`::ffff:x.x.x.x` → `x.x.x.x`).

## Desktop 1.0.0

- Rewrote **Beacon Desktop** in **100% pure Rust** using **Tauri 2 + Leptos (Rust → WebAssembly via Trunk)**, completely removing TypeScript, React, Node.js, npm, and Vite while preserving 1-to-1 visual and functional parity.
- Moved window controls, OS platform detection, and in-app updater progress (`tauri-plugin-updater`) into native Rust Tauri commands with direct IPC bridging from WASM.
- Expanded localization to **14 languages**: English, Ukrainian, Polish, German, Spanish, French, Italian, Portuguese, Turkish, Simplified Chinese, Japanese, Korean, Arabic, and Hindi — with a 2-column language picker, CJK/Arabic/Devanagari font fallbacks, and full **RTL layout support** for Arabic (keeping IP addresses, ports, and telemetry values strictly LTR).
- Updated GitHub Actions desktop release workflow and local build scripts to compile directly with Rust, `trunk`, and `tauri-cli` across Windows, Linux, and macOS (x64 & ARM64) without Node.js.

## 2.3.0

- Replaced subprocess-per-IP reverse DNS lookups with thread-safe in-process `socket.gethostbyaddr()` workers and expanded provider detection (AWS, GitHub, Fastly, Akamai, Apple, Meta, Steam, Telegram, DigitalOcean, Hetzner, Oracle Cloud, Twitch).
- Moved live TUI scanning to a background thread, cached `first_seen` timestamps in `ConnectionHistoryDB` to remove N+1 SQLite queries, and cached `whitelist.json` by `(mtime_ns, size)`.
- Added `--once` and `--json` output modes (including `--history --json` and `--once --suspicious`).
- Surfaced `AccessDenied` / `PermissionError` clearly via `PythonEngine.last_error` and an in-TUI error banner instead of silently returning empty results.
- Added `j`/`k`, `PGUP`/`PGDN`, `g`/`G`, and `LEFT`/`RIGHT` navigation with list-end clamping, and removed the unused `--beacon-internal-resolve-ip` flag and dead trust-removal fallback.
- Refreshed the TUI with rounded panel borders, a compact header with inline tabs and KPI dots, table scroll indicators, a richer socket inspector, a single-line adaptive footer (including `E` and `Q`), fixed `reserved_lines`, and rebalanced table column ratios.

## 2.2.1

- Fixed PyPI project README asset and documentation links.

## 2.2.0

- Added selectable Python and Rust socket-scanning engines for the terminal application.
- Updated connection signal naming and retained migration support for existing local history databases.
- Removed the browser-based application and its runtime dependencies.
- Reframed the project around local network visibility; a separate Rust desktop application remains planned.
