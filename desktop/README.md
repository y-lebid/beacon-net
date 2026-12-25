# Beacon Desktop

Beacon Desktop is a separate native application built with a React and TypeScript interface, Tauri 2, and a Rust monitoring backend. The webview renders presentation only; socket enumeration, classification, trust storage, and SQLite history stay in Rust.

## Development

Install Node.js LTS, Rust with the MSVC toolchain, and the WebView2 runtime. From this directory:

```console
npm install
npm run tauri dev
```

Build the Windows executable and NSIS installer with:

```console
npm run tauri build
```

For a local install-flow check (build, run the installer, verify the desktop shortcut, and launch the installed app), run this from the repository root:

```powershell
.\desktop\build-installer.ps1 -Install -LaunchAfterInstall
```

To only create the installer, run `.\desktop\build-installer.ps1`.

On Linux, `npm run tauri build` creates AppImage, Debian (`.deb`), and RPM (`.rpm`) packages. On macOS, it creates `.app` bundles and `.dmg` installers using the native Overlay titlebar, system menu, and ad-hoc signing configured in `src-tauri/tauri.macos.conf.json`. The release workflow builds only Beacon Desktop (Rust backend plus its bundled UI), independently of the Python CLI and PyPI package. Push a `desktop-v*` tag to publish Windows (`x64`/`ARM64` setup and portable `.exe`), Linux (`x64`/`ARM64` `.deb`, `.rpm`, `.AppImage`, `.tar.gz`), and macOS (`arm64` Apple Silicon and `x64` Intel `.dmg` and `.app.tar.gz`) release assets; updater signatures are stored separately in the `desktop-latest` manifest.

The Tauri development command launches the app with Vite. To run the packaged release executable without Vite, build it with `npm run tauri build`, then launch `src-tauri/target/release/beacon-desktop.exe` on Windows.

The app currently scans TCP connections and stores its local history and trust ledger in the Beacon data directory. It does not block traffic.
