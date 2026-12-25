<h1 align="center">
  <img src="assets/beacon-banner.png" alt="Beacon — outbound network visibility" width="100%">
</h1>

<p align="center">
  <a href="#download"><b>Download</b></a>
  &nbsp;·&nbsp;
  <a href="#engine-switch">Engine switch</a>
  &nbsp;·&nbsp;
  <a href="#desktop-application">Desktop app</a>
  &nbsp;·&nbsp;
  <a href="#build">Build</a>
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

## Engine switch

Press `E` in the live terminal view to switch between Python and Rust during a session. Beacon scans immediately with the selected engine. Rust must be available as a native extension.

![Beacon terminal switching between Python and Rust engines; IP addresses are hidden](assets/engine-switch-python-rust.gif)

## Desktop application

Beacon Desktop is a separate native application with a React interface inside Tauri 2. Socket scanning, classification, trust storage, and SQLite history run in Rust. The terminal package remains a separate Python application.

![Beacon Desktop live radar and connection inspector](assets/desktop.png)

Download prebuilt packages from [GitHub Releases](https://github.com/y-lebid/beacon-net/releases/latest):

- **Windows (`x64` / `ARM64`):** installer (`-setup.exe`) and portable (`-portable.exe`)
- **Linux (`x64` / `ARM64`):** `.deb` and `.rpm` (recommended for desktop shortcuts and in-app updates), plus portable `.AppImage` and `.tar.gz`
- **macOS (`Apple Silicon` / `Intel`):** `.dmg` installer (`Beacon-*-macos-arm64.dmg`, `Beacon-*-macos-x64.dmg`). Builds are ad-hoc signed; on first launch, if Gatekeeper blocks the app, click **Open Anyway** in **System Settings → Privacy & Security** (or run `xattr -cr /Applications/Beacon.app`).

To run the desktop app locally, install Node.js LTS, Rust, and the Windows WebView2 runtime, then run:

```console
cd desktop
npm install
npm run tauri dev
```

The first run downloads the JavaScript and Rust dependencies. Build the Windows executable and installer with `npm run tauri build`. Linux builds produce AppImage, Debian (`.deb`), and RPM (`.rpm`) packages. macOS builds produce `.app` bundles and `.dmg` installers. Desktop release packaging is handled separately from the terminal CLI and PyPI workflows.

## Local data

The trust list and connection history are stored under `~/.beacon` (on Windows, `%USERPROFILE%\.beacon`). Beacon observes socket metadata; it does not block network traffic. Signal labels are visibility hints, not malware verdicts.

## Build

```console
python -m pip install -e ".[dev]"
```

Native Rust scanner sources are in [`native/rust`](native/rust). For available CLI options, run `beacon --help`.

## License

MIT. See [LICENSE](LICENSE).
