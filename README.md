<h1 align="center">
  <img src="assets/beacon-banner.png" alt="Beacon — outbound network visibility" width="100%">
</h1>

<p align="center">
  <a href="https://github.com/y-lebid/beacon-net/releases/latest"><img src="https://img.shields.io/badge/Desktop-v1.0.3-4B89FF?style=flat-square&logo=rust&logoColor=white" alt="Desktop v1.0.3"></a>
  <a href="https://pypi.org/project/beacon-net/"><img src="https://img.shields.io/pypi/v/beacon-net?style=flat-square&label=CLI&color=3B82F6" alt="PyPI CLI"></a>
  <img src="https://img.shields.io/badge/UI-100%25%20Rust%20%28Leptos%20%2B%20Tauri%202%29-EA580C?style=flat-square" alt="100% Rust">
  <img src="https://img.shields.io/badge/Languages-14%20%28incl.%20CJK%20%26%20RTL%29-10B981?style=flat-square" alt="14 Languages">
  <img src="https://img.shields.io/badge/Platforms-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-64748B?style=flat-square" alt="Windows, Linux, macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-A855F7?style=flat-square" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#download"><b>Download</b></a>
  &nbsp;·&nbsp;
  <a href="#terminal-application">Terminal app</a>
  &nbsp;·&nbsp;
  <a href="#desktop-application">Desktop app</a>
  &nbsp;·&nbsp;
  <a href="#build">Build</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/y-lebid/beacon-net/discussions">Discussions</a>
  &nbsp;·&nbsp;
  <a href="README.uk.md">Українська</a>
</p>

<p align="center">See what your applications connect to.</p>

Beacon is a local network visibility tool. Its terminal app shows outbound connections by process, destination, port, and connection state.

## Download

Install the terminal package from PyPI (recommended with `pipx`):

```console
pipx install beacon-net
beacon
```

Or with `pip`:

```console
python -m pip install beacon-net
beacon
```

Choose a scanner when starting Beacon:

```console
beacon --engine python
beacon --engine rust
```

`auto` is the default. It selects Rust when the native extension is installed and otherwise uses Python. PyPI provides native Rust wheels for Windows and Linux on x64 and ARM64; pip selects a compatible wheel automatically. Source installs build the extension with Rust and maturin.

For non-interactive snapshots or scripting:

```console
beacon --once
beacon --json
beacon --history --json
```

## Terminal application

Beacon CLI (`v2.4.1`) runs a fast Flagship Studio Dark terminal UI with live trace sparkline, signal filtering, search, reverse DNS, and instant trust rules. Press `E` in the live terminal view to switch to the native **Rust** scanning engine (or back to **Python**) on the fly — Beacon rescans immediately with the selected engine.

![Beacon Terminal — Live Radar TUI (press E to switch to the Rust engine)](assets/terminal.png)

## Desktop application

Beacon Desktop (`v1.0.3`) is a **100% pure Rust** native application built with **Tauri 2** and **Leptos** (Rust → WebAssembly via Trunk) — with zero TypeScript, React, or Node.js dependencies. Socket scanning, classification, trust storage, window controls, auto-updates, and SQLite history run in native Rust. Includes **14 interface languages** (English, Ukrainian, Polish, German, Spanish, French, Italian, Portuguese, Turkish, Simplified Chinese, Japanese, Korean, Arabic with RTL support, and Hindi), Flagship Studio Dark design, and Arctic Winter Mode. The terminal package remains a separate Python application.

![Beacon Desktop — Live Radar and Inspector](assets/desktop.png)

Download prebuilt packages from [GitHub Releases](https://github.com/y-lebid/beacon-net/releases/latest):

- **Windows (`x64` / `ARM64`):** installer (`-setup.exe`) and portable (`-portable.exe`)
- **Linux (`x64` / `ARM64`):** `.deb` and `.rpm` (recommended for desktop shortcuts and in-app updates), plus portable `.AppImage` and `.tar.gz`
- **macOS (`Apple Silicon` / `Intel`):** `.dmg` installer (`Beacon-*-macos-arm64.dmg`, `Beacon-*-macos-x64.dmg`). Builds are ad-hoc signed; on first launch, if Gatekeeper blocks the app, click **Open Anyway** in **System Settings → Privacy & Security** (or run `xattr -cr /Applications/Beacon.app`).

To run the desktop app locally, install Rust (with the `wasm32-unknown-unknown` target), `trunk`, and `tauri-cli` (plus WebView2 on Windows or WebKitGTK 4.1 on Linux), then run:

```console
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
cd desktop
cargo tauri dev
```

Build native executables and installers with `cargo tauri build`. Windows builds produce NSIS setup and portable executables. Linux builds produce AppImage, Debian (`.deb`), and RPM (`.rpm`) packages. macOS builds produce `.app` bundles and `.dmg` installers. Desktop release packaging is handled separately from the terminal CLI and PyPI workflows.

## Local data

The trust list and connection history are stored under `~/.beacon` (on Windows, `%USERPROFILE%\.beacon`). Beacon observes socket metadata; it does not block network traffic. Signal labels are visibility hints, not malware verdicts.

## Build

```console
python -m pip install -e ".[dev]"
```

Native Rust scanner sources are in [`native/rust`](native/rust). For available CLI options, run `beacon --help`.

## License

MIT. See [LICENSE](LICENSE).
