# Changelog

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
