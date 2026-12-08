![Beacon — Outbound Network Telemetry](assets/beacon-net-social-preview-v2.1.0.jpeg)

# Beacon

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release)](https://github.com/y-lebid/beacon-net/releases)
[![PyPI](https://img.shields.io/pypi/v/beacon-net?label=PyPI)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=7CC4B0)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars)](https://github.com/y-lebid/beacon-net/stargazers)
[![Report Bug](https://img.shields.io/badge/Report-a%20bug-2ea44f?logo=github)](https://github.com/y-lebid/beacon-net/issues/new)
[![Monobank](https://img.shields.io/badge/Monobank-Donate%20🐈‍⬛-000000?style=flat&labelColor=1D2026&color=FA5255)](https://send.monobank.ua/jar/9pR25PQ1MV)

**English** · [Українська](README.uk.md)

**Beacon** is a local outbound network monitor. It shows which processes connect to public IPv4 and IPv6 hosts, groups duplicate sockets, resolves reverse DNS in the background, classifies connections with `roast` levels, and stores activity in a local SQLite database.

> [!NOTE]
> The `beacon-net` PyPI package provides the terminal interface (CLI/TUI). The local web dashboard is available from a source install with the `[web]` extra and in release binaries.

## Features

- **Live connection monitoring:** see the process, PID, remote host, port, and socket state.
- **Socket grouping:** combine repeated connections from the same process to the same target.
- **Background reverse DNS:** non-blocking PTR lookups with caching and best-effort labels for known providers.
- **Interactive terminal and web interfaces:** browse live connections, history, and the trusted-process list; inspect sockets and manage trust.
- **SQLite history:** retain observations and identify targets first seen by Beacon.

### Roast levels

| Level | Condition | Meaning |
| :--- | :--- | :--- |
| `RAW` | Socket state is not `ESTABLISHED` | A transient, pending, or lingering socket state |
| `SIZZLING` | Trusted process, port `80` / `443` / `53`, `ESTABLISHED` | Typical web or DNS activity |
| `CRISPY` | Trusted process, other port, `ESTABLISHED` | A trusted process using a non-standard port |
| `BURNT` | Untrusted process, `ESTABLISHED` | An active external connection outside the trust list |

See [docs/roast-levels.md](docs/roast-levels.md) for the classification rules.

## Architecture

```mermaid
flowchart TB
  subgraph OS["Operating system and network"]
    SOCK["OS sockets (psutil.net_connections)"]
    PTR["Background PTR resolver"]
    EXT["External WHOIS / RDAP (on demand)"]
  end

  subgraph CORE["Beacon core (src/beacon)"]
    MON["NetworkMonitor: public-IP filtering, grouping, roast"]
    CFG["Process trust list"]
    SEC["Protected local paths"]
    DB["ConnectionHistoryDB (SQLite WAL)"]
  end

  subgraph UI["User interfaces"]
    TUI["Terminal TUI"]
    WEB["FastAPI on 127.0.0.1:8765"]
    BROWSER["Web dashboard"]
  end

  SOCK --> MON
  MON -->|"Async IP lookup"| PTR
  PTR -->|"Hostname and provider"| MON
  CFG --> MON
  SEC --> CFG
  SEC --> DB
  MON -->|"Observations"| DB
  MON --> TUI
  DB -->|"History and NEW flags"| TUI
  CFG <-->|"Trust / untrust"| TUI
  MON --> WEB
  DB -->|"History API"| WEB
  CFG <-->|"Session-token API"| WEB
  WEB <-->|"WebSocket and JSON API"| BROWSER
  BROWSER -.->|"Optional lookup"| EXT
```

- **Monitor:** reads public internet sockets, groups repeated targets, and assigns roast levels.
- **Local state:** the trust list and SQLite history stay on the device; protected paths use restrictive permissions where supported.
- **Interfaces:** the terminal UI and optional local web dashboard present live snapshots and history. External WHOIS/RDAP lookups happen only when requested.

## Install

Python **3.10 or newer** is required for package and source installs.

### PyPI package (CLI/TUI)

```bash
python -m pip install beacon-net
```

### Prebuilt binaries (CLI and web dashboard)

Download the build for your platform and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/y-lebid/beacon-net/releases). Verify the checksum before running a binary:

```bash
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell: compare this value with the matching entry in SHA256SUMS.txt
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

### Install from source (including the web dashboard)

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
python -m venv .venv
```

Activate the virtual environment, then install the web extra:

```bash
# Linux / macOS
source .venv/bin/activate
python -m pip install -e ".[web]"
```

```powershell
# Windows PowerShell
.venv\Scripts\Activate.ps1
python -m pip install -e ".[web]"
```

## Run Beacon

Start the interactive terminal monitor:

```bash
beacon
```

Common options:

```bash
beacon --interval 2          # Scan every 2 seconds
beacon --top 50              # Limit rows per scan
beacon --no-dns              # Disable reverse DNS
beacon --history             # Print SQLite history and exit
beacon --clear-history       # Clear connection history and exit
beacon --version             # Show the version
```

After installing from source with `[web]`, start the local dashboard with:

```bash
python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

## Data and privacy

- The whitelist and history database are stored under `~/.beacon` (`%USERPROFILE%\.beacon` on Windows).
- The web server binds to `127.0.0.1` and uses a per-run session token.
- Reverse DNS runs in the background. An external WHOIS/RDAP lookup is opened only when selected.

## Documentation

- [Roast-level rules](docs/roast-levels.md)
- [English user guide v2.0.0rc1 (Markdown)](docs/beacon-v2.0.0rc1-en.md)
- [Український посібник v2.0.0rc1 (Markdown)](docs/beacon-v2.0.0rc1-uk.md)
- [Release notes for v2.1.0](docs/releases/v2.1.0.md)
- [CHANGELOG.md](CHANGELOG.md)
