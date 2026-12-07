# Beacon

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release)](https://github.com/y-lebid/beacon-net/releases)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=7CC4B0)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars)](https://github.com/y-lebid/beacon-net/stargazers)
[![Report Bug](https://img.shields.io/badge/Report-a%20bug-2ea44f?logo=github)](https://github.com/y-lebid/beacon-net/issues/new)
[![Monobank](https://img.shields.io/badge/Monobank-Donate%20🐈‍⬛-000000?style=flat&labelColor=1D2026&color=FA5255)](https://send.monobank.ua/jar/9pR25PQ1MV)

**English** · [Українська](README.uk.md)

Beacon is a local network monitor that shows which processes connect to public internet hosts. Version `2.0.0rc1` is the first release candidate for Beacon 2.0. It includes a live terminal view, a local web dashboard, background reverse DNS, and SQLite connection history.

> This is pre-release software. Use the source installation below or the GitHub pre-release binaries to try `2.0.0rc1`. The terminal-only PyPI package will be published by the project maintainer after the CLI release is finalized. Until then, `pip install beacon-net` installs the latest version already available on PyPI, if any.

The planned PyPI distribution will contain the terminal CLI only. The web dashboard remains available from a source checkout with the `[web]` extra and in the standalone GitHub release binaries.

### Documentation

- [English user guide (PDF)](docs/beacon-v2.0.0rc1-en.pdf)
- [Український посібник (PDF)](docs/beacon-v2.0.0rc1-uk.pdf)
- [English guide source](docs/beacon-v2.0.0rc1-en.md) · [українське джерело](docs/beacon-v2.0.0rc1-uk.md)
- [Roast-level rules](docs/roast-levels.md)

## Dashboard

![Beacon 2.0 web dashboard with live connection telemetry, roast levels, and process details](assets/web-dashboard.png)

*Live Beacon dashboard. Remote endpoint values in this screenshot have been blurred.*

The terminal dashboard is also available:

![Beacon terminal dashboard showing grouped outbound targets and roast levels](assets/preview.png)

The animated preview uses illustrative data:

![Illustrative Beacon dashboard demo](assets/demo.gif)

## Features

- Monitor public IPv4 and IPv6 connections by process, remote target, port, and socket state.
- Group duplicate sockets and refresh the terminal or web dashboard once per second by default.
- Inspect a connection in the web dashboard for its executable path, local port, and first history observation; copy an IP or open an external WHOIS/RDAP lookup.
- Resolve reverse DNS in the background with a bounded cache. Recognize Google, Cloudflare, Discord, and Microsoft hostnames when DNS provides a matching PTR name.
- Classify connections as `RAW`, `SIZZLING`, `CRISPY`, or `BURNT` based on socket state, process trust, and destination port ([classification details](docs/roast-levels.md)).
- Save connection history in a local SQLite database and filter new or suspicious targets.
- Manage the process whitelist in the dashboard or CLI.

Reverse DNS depends on the local network resolver and remote PTR records. Provider labels are best-effort hostname matches, not verified ownership or safety ratings. WHOIS/RDAP opens an external lookup only when selected.

## Install

### PyPI package

After the terminal CLI package is published, install it with:

```bash
python -m pip install beacon-net
```

Until then, this command will not install the `2.0.0rc1` pre-release.

### Prebuilt release binaries

When release assets are published, download the matching binary and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/y-lebid/beacon-net/releases). Available build targets are Windows x64/ARM64 and Linux x64/ARM64. Run `beacon.bat` on Windows or extract the Linux archive and run `./beacon`.

Verify a downloaded file against `SHA256SUMS.txt`:

```bash
sha256sum -c SHA256SUMS.txt
```

On Windows, calculate the executable hash with PowerShell and compare it to its entry in the checksum file:

```powershell
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

### Try the 2.0.0 release candidate from source

Python 3.10 or newer is required.

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
git checkout v2.0.0rc1
python -m venv .venv
```

Activate the environment, then install the web dependencies:

```bash
# Linux / macOS
source .venv/bin/activate

# Windows PowerShell
.venv\Scripts\Activate.ps1

python -m pip install -e ".[web]"
```

## Run Beacon

Start the terminal monitor:

```bash
beacon
```

Start the local web dashboard at `http://127.0.0.1:8765`:

```bash
beacon --web
```

Change the refresh interval or web port:

```bash
beacon --interval 2
beacon --web --port 9000
```

Other CLI commands:

```bash
beacon --version
beacon --whitelist
beacon --trust ExampleApp.exe
beacon --history --limit 100
beacon --history --suspicious
```

`--suspicious` shows `BURNT` and `CRISPY` history records. `--limit` must be a positive number and defaults to 30.

The web server binds to `127.0.0.1` and is intended for local use. It uses a per-run session token for dashboard API and WebSocket access.

## Data and privacy

Beacon stores its whitelist and history database under `~/.beacon` (`%USERPROFILE%\.beacon` on Windows). On POSIX systems, Beacon uses owner-only directory and file permissions and checks for symlinks on protected paths. On Windows, access follows the current user's directory permissions and ACLs.

History stays in the local SQLite database unless you choose an external lookup. Observation counts accumulate socket counts across scans; they do not represent distinct TCP sessions. Beacon may need elevated permissions to inspect sockets owned by protected processes. Without access, a process can appear as restricted or unknown.

## Status screens beta

The separate pause/error status screens are experimental and disabled by default. The normal dashboard remains the default experience. To preview the beta in PowerShell, set `BEACON_STATUS_BETA=1` before starting Beacon; see [beta instructions](beta/status-pages/README.md).

## Development

Install development and web dependencies:

```bash
python -m pip install -e ".[dev,web]"
```

The PDF guides are generated from the Markdown sources with `python scripts/build_user_guides.py` (requires Chrome, Chromium, or Edge).

For release maintainers only: `python scripts/build_cli_dist.py` prepares the terminal-only PyPI artifacts under `dist/pypi-cli/`. Users do not need to build these files; install the published package with pip after release.

Run the automated checks locally with `pytest -v`. GitHub Actions runs the suite on Python 3.10–3.14 and performs Bandit and `pip-audit` scans. Release builds are produced from version tags for Windows and Linux x64/ARM64.

## Release status

`2.0.0rc1` is a preview release of Beacon 2.0. Features and behavior may change before the stable release. Feedback and bug reports are welcome.
