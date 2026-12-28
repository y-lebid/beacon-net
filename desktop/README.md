# Beacon Desktop

Beacon Desktop is a 100% Rust native application built with a Leptos (Rust → WebAssembly) interface, Tauri 2, and a native Rust monitoring backend. No Node.js, npm, or TypeScript is required; socket enumeration, classification, trust storage, window controls, auto-updates, and SQLite history stay in native Rust while the reactive UI (supporting 14 languages including CJK and Arabic RTL) compiles directly to WASM via Trunk.

## Development

Install Rust (with the `wasm32-unknown-unknown` target), `trunk`, and `tauri-cli`:

```console
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
```

On Windows, ensure the MSVC toolchain and WebView2 runtime are installed. On Linux, install `webkit2gtk4.1-devel` / `libwebkit2gtk-4.1-dev` and `gtk3-devel` / `libgtk-3-dev`. From this directory:

```console
cargo tauri dev
```

Build the native executable and platform installers with:

```console
cargo tauri build
```

For a local Windows install-flow check (build, run the installer, verify the desktop shortcut, and launch the installed app), run this from the repository root:

```powershell
.\desktop\build-installer.ps1 -Install -LaunchAfterInstall
```

To only create the installer, run `.\desktop\build-installer.ps1`.

On Linux, `cargo tauri build` creates AppImage, Debian (`.deb`), and RPM (`.rpm`) packages. On macOS, it creates `.app` bundles and `.dmg` installers using the native Overlay titlebar, system menu, and ad-hoc signing configured in `src-tauri/tauri.macos.conf.json`. The release workflow builds only Beacon Desktop (pure Rust backend + WASM UI), independently of the Python CLI and PyPI package. Push a `desktop-v*` tag to publish Windows (`x64`/`ARM64` setup and portable `.exe`), Linux (`x64`/`ARM64` `.deb`, `.rpm`, `.AppImage`, `.tar.gz`), and macOS (`arm64` Apple Silicon and `x64` Intel `.dmg` and `.app.tar.gz`) release assets; updater signatures are stored separately in the `desktop-latest` manifest.

The Tauri development command launches the app with Trunk live reload (`trunk serve`). To run the packaged release executable directly, build it with `cargo tauri build`, then launch `target/release/beacon-desktop` (or `beacon-desktop.exe` on Windows).

The app currently scans TCP connections and stores its local history and trust ledger in the Beacon data directory. It does not block traffic.
