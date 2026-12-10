# Beacon

**See every connection. Miss no signal.**

Beacon is a local-first network telemetry and process monitoring tool. It provides a live view of outbound network activity, showing which processes are connecting, where they connect, and how those connections are classified.

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?style=flat-square&label=version)](https://github.com/y-lebid/beacon-net/releases)
[![PyPI](https://img.shields.io/pypi/v/beacon-net?style=flat-square&label=PyPI)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?style=flat-square)](LICENSE)

**Python · psutil · Rich · SQLite · FastAPI**

[English](README.md) · [Українська](README.uk.md)

---

## Overview

Beacon acts as a network radar for outbound process activity. Instead of presenting an unstructured list of sockets, it groups repeated connections and provides process-level context in an interactive terminal interface.

### Core capabilities

| Capability | Description |
| :--- | :--- |
| **Live socket monitoring** | Inspect outbound connections with process name, PID, executable path, remote IP, port, hostname, and socket state. |
| **Connection grouping** | Group repeated sockets belonging to the same process and remote target. |
| **Signal classification** | Classify connections using process trust, destination port, and socket state. |
| **Background reverse DNS** | Resolve remote IP addresses through background PTR lookups with caching. |
| **Connection history** | Store observations in SQLite and identify targets first seen by Beacon. |
| **Process trust list** | Add or remove trusted process names from the interactive interface. |
| **Web dashboard** | Open an optional local browser dashboard with live telemetry and historical context. |

---

## Architecture

### Current implementation

The current release uses a Python monitoring pipeline. `psutil` enumerates Internet sockets; Beacon then filters, groups, resolves, classifies, and presents the collected connection data.

```mermaid
flowchart TB
    OS["Operating system"] --> PS["Socket enumeration<br/>psutil"]
    PS --> MON["Network monitor"]

    TRUST["Process trust list<br/>whitelist.json"] --> MON

    MON --> DNS["Background PTR resolver"]
    DNS --> CLASS["Signal classification"]

    CLASS --> DB["SQLite history"]
    CLASS --> TUI["Interactive terminal UI"]
    CLASS --> WEB["Local web dashboard"]

    DB --> WEB

    classDef core fill:#172235,stroke:#58a6ff,color:#e6edf3
    classDef data fill:#14251f,stroke:#3fb950,color:#e6edf3
    classDef ui fill:#1b1d2b,stroke:#bc8cff,color:#e6edf3

    class PS,MON,CLASS core
    class TRUST,DNS,DB data
    class TUI,WEB ui
```

### Planned multi-language architecture

A future development direction is to separate OS-specific socket enumeration from the monitoring pipeline and introduce interchangeable scanning engines.

```mermaid
flowchart TB
    OS["Operating system APIs"] --> DISP["Engine dispatcher"]

    DISP --> RUST["Rust engine<br/>PyO3"]
    DISP --> CPP["C++17 engine<br/>pybind11"]
    DISP --> PY["Python engine<br/>psutil fallback"]

    RUST --> CORE["Unified monitoring interface"]
    CPP --> CORE
    PY --> CORE

    CORE --> CLASS["Signal classification"]
    CLASS --> DNS["Background DNS"]
    CLASS --> DB["SQLite history"]
    CLASS --> TUI["Terminal UI"]
    CLASS --> API["Local web API"]

    DB --> API
    API --> WEB["Browser dashboard"]

    classDef native fill:#172235,stroke:#58a6ff,color:#e6edf3
    classDef core fill:#14251f,stroke:#3fb950,color:#e6edf3
    classDef ui fill:#1b1d2b,stroke:#bc8cff,color:#e6edf3

    class RUST,CPP,PY native
    class DISP,CORE,CLASS core
    class TUI,API,WEB ui
```

**Planned engineering goals:**

- **Multiple scanning engines:** Rust, C++17, and Python implementations.
- **Shared interface:** interchangeable engines returning a consistent data structure.
- **Native performance:** move performance-sensitive socket enumeration into compiled components.
- **Python fallback:** retain a Python implementation for compatibility and portability.
- **Cross-engine consistency:** test that each engine produces equivalent results.

> The multi-language architecture is a roadmap concept. The current release is Python-based; Rust, C++, PyO3, and pybind11 backends are not included yet. Performance benchmarks will be published only after the engines are implemented and measured under comparable conditions.

---

## Signal classification

Beacon assigns a signal level to each observed connection using three inputs:

1. Whether the process name is present in the local trust list.
2. Whether the remote port is one of the standard ports recognized by the current rules.
3. Whether the socket state is `ESTABLISHED`.

| Signal | Current rule | Interpretation |
| :--- | :--- | :--- |
| `UNKNOWN` | Untrusted process with an `ESTABLISHED` connection | An active connection from a process that is not in the trust list. |
| `PORT-DRIFT` | Trusted process, non-standard port, `ESTABLISHED` | A trusted process using a port outside `80`, `443`, and `53`. |
| `TRUSTED` | Trusted process, port `80`, `443`, or `53`, `ESTABLISHED` | A connection matching the current trusted-process and standard-port rules. |
| `TRANSIENT` | Any other socket state | A connection that is not currently established. |

**Terminology note:** these are the proposed public-facing names for the rebranded Beacon concept. The current code and terminal interface still use the legacy internal labels `BURNT`, `CRISPY`, `SIZZLING`, and `RAW`. The labels will need to be renamed in the implementation as part of the rebrand.

> [!WARNING]
> Signal classification is heuristic, not a malware verdict. An untrusted process is not necessarily malicious, and a trusted process can still behave unexpectedly. Beacon is a visibility and monitoring tool; it does not block connections or replace endpoint security software.

---

## Installation

**Requirements:** Python 3.10 or newer.

### Install from PyPI

```bash
python -m pip install beacon-net
```

### Install with the optional web dashboard

```bash
python -m pip install "beacon-net[web]"
```

### Install from source

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
python -m venv .venv
```

Activate the environment and install the package.

**Linux:**

```bash
source .venv/bin/activate
python -m pip install -e .
```

**Windows PowerShell:**

```powershell
.venv\Scripts\Activate.ps1
python -m pip install -e .
```

To include the optional web dashboard, install the `web` extra:

```bash
python -m pip install -e ".[web]"
```

---

## Usage

Start the interactive terminal monitor:

```bash
beacon
```

### CLI options

| Option | Description |
| :--- | :--- |
| `-i`, `--interval` | Refresh interval in seconds. Default: `1.0`; accepted range: `0.2`–`60`. |
| `-n`, `--top` | Maximum number of rows to scan per refresh. Default: `100`. |
| `--no-dns` | Disable reverse DNS lookups and display IP addresses only. |
| `--history` | Print stored connection history and exit. |
| `--suspicious` | With `--history`, show only entries classified as suspicious or untrusted. |
| `--limit` | Maximum number of history records to display. Default: `200`. |
| `--clear-history` | Clear stored connection history and exit. |
| `--web` | Launch the local web dashboard instead of the terminal interface. |
| `--port` | Web dashboard port. Default: `8765`. |
| `-v`, `--version` | Print the installed Beacon version. |

Examples:

```bash
beacon --interval 2
beacon --top 50
beacon --no-dns
beacon --history --limit 100
beacon --history --suspicious
beacon --clear-history
```

### Web dashboard

Install the optional web dependencies, then run:

```bash
beacon --web
```

To use a different port:

```bash
beacon --web --port 9000
```

The dashboard is served locally at `http://127.0.0.1:8765` by default.

---

## Terminal controls

| Key | Action |
| :--- | :--- |
| `↑` / `↓` | Navigate through rows. |
| `Enter` | Open or close the connection inspector. |
| `T` | Add or remove the selected process from the trust list. |
| `F` | Cycle through signal filters. |
| `/` | Search by process, IP address, or hostname. |
| `Tab` | Switch between Live, History, and Whitelist views. |
| `1` / `2` / `3` | Open Live, History, or Whitelist views directly. |
| `Space` | Pause or resume scanning. |
| `Esc` | Close the inspector or exit/clear search. |
| `Q` | Quit Beacon. |

---

## Local data & privacy

Beacon stores its configuration and connection history locally.

| Data | Location |
| :--- | :--- |
| Process trust list | `~/.beacon/whitelist.json` |
| Connection history | `~/.beacon/history.db` |

On Windows, `~` resolves to the current user's home directory, typically `%USERPROFILE%`.

**Network and privacy notes:**

- Socket enumeration and classification are performed locally.
- Beacon does not send connection telemetry to a third-party analytics service.
- Reverse DNS resolution performs DNS lookups for remote IP addresses when enabled. Use `--no-dns` to disable these lookups.
- The optional web dashboard binds to `127.0.0.1`, not to all network interfaces.
- The dashboard uses a per-session token for its protected endpoints and WebSocket connection.
- WHOIS/RDAP lookups, where available in the dashboard, are initiated on demand.

---

## Development roadmap

The following items describe the planned direction; they should not be interpreted as features already available in the current release.

- [x] Python-based socket monitoring.
- [x] Interactive terminal interface.
- [x] Process trust list.
- [x] SQLite connection history.
- [x] Background reverse DNS resolution.
- [x] Optional local web dashboard.
- [ ] Shared scanning-engine interface.
- [ ] Rust scanning backend (PyO3).
- [ ] C++17 scanning backend (pybind11).
- [ ] Automatic engine selection.
- [ ] Cross-engine consistency tests.
- [ ] Reproducible engine benchmarks.

---

## Documentation

- [Release notes](docs/releases/)
- [Changelog](CHANGELOG.md)
- [English user guide](docs/beacon-v2.0.0rc1-en.md)
- [Український посібник](docs/beacon-v2.0.0rc1-uk.md)

---

## License

Beacon is released under the [MIT License](LICENSE).

Found a bug or have an idea? [Open an issue](https://github.com/y-lebid/beacon-net/issues/new).
