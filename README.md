<p align="left">
  <img src="assets/beacon-net-social-preview-v2.1.0.jpeg" alt="Beacon — Outbound Network Telemetry" width="100%">
</p>

# 🥓 Beacon

**See which processes are making outbound connections.**

A live radar for outbound network activity in your terminal. At a glance, see which process is connecting, where it is going, which port it uses, and how the connection is classified.

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release&color=50fa7b)](https://github.com/y-lebid/beacon-net/releases)
[![PyPI](https://img.shields.io/pypi/v/beacon-net?label=PyPI&color=8be9fd)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=bd93f9)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars&color=ffb86c)](https://github.com/y-lebid/beacon-net/stargazers)

**English** · [Українська](README.uk.md)

<!-- TODO: Add a short TUI GIF showing tab switching and row selection.
<p align="left"><img src="assets/tui-live.gif" alt="Beacon TUI" width="100%"></p>
-->

---

![Features](https://img.shields.io/badge/-FEATURES-ff5555?style=for-the-badge)

- 🔴 **Live radar.** View the process, PID, remote host, port, and socket state together.
- 🟣 **Socket grouping.** Repeated sockets from the same process to the same target appear as one row with a count.
- 🔵 **Background reverse DNS.** Non-blocking PTR lookups use a cache and best-effort provider identification.
- 🟢 **SQLite history.** Observations stay local; targets first seen by Beacon are marked `NEW`.
- 🟡 **Trust list.** Press `T` to trust a process or remove it from the list.

---

![Roast levels](https://img.shields.io/badge/-ROAST_LEVELS-ffb86c?style=for-the-badge)

| Level | Condition | Meaning |
| :--- | :--- | :--- |
| 🔴 `BURNT` | Untrusted process, `ESTABLISHED` | An active external connection outside the trust list |
| 🟡 `CRISPY` | Trusted process, non-standard port, `ESTABLISHED` | A trusted process using an unusual port |
| 🟢 `SIZZLING` | Trusted process, port `80` / `443` / `53`, `ESTABLISHED` | Typical web or DNS activity |
| ⚪ `RAW` | Socket state is not `ESTABLISHED` | A transient, pending, or lingering socket state |

Full classification rules: [docs/roast-levels.md](docs/roast-levels.md)

> [!WARNING]
> Roast levels are **heuristics, not malware verdicts**. `BURNT` only means an untrusted process has an active connection; it does not mean that the process is malicious. Check the executable path in the socket inspector before taking action.
>
> Beacon is not an antivirus and does not block connections.

---

![Architecture](https://img.shields.io/badge/-ARCHITECTURE-f1fa8c?style=for-the-badge)

```mermaid
flowchart TB
  SOCK["OS sockets · psutil"] --> MON["Monitor<br/>filter · group · classify"]
  TRUST["Trust list"] --> MON
  MON --> DNS["Background PTR lookup"]
  DNS --> MON
  MON --> DB["SQLite history"]
  MON --> TUI["Terminal TUI"]
  MON --> API["Local web API"]
  DB --> API
  API --> WEB["Browser dashboard"]
  WEB -. on demand .-> EXT["WHOIS / RDAP"]

  classDef core fill:#1c2333,stroke:#58a6ff,color:#e6edf3
  classDef store fill:#11141d,stroke:#50fa7b,color:#e6edf3
  classDef ui fill:#11141d,stroke:#8be9fd,color:#e6edf3
  classDef ext fill:#1f1212,stroke:#ff5555,color:#e6edf3
  class MON core
  class DB,TRUST store
  class TUI,WEB ui
  class EXT ext
```

- **Monitor.** Reads public network sockets, groups repeated targets, and assigns roast levels.
- **Local data.** The trust list and SQLite history stay on the device.
- **Interfaces.** The TUI shows live activity; the web dashboard adds history and details. WHOIS/RDAP opens only when requested.

---

![Install](https://img.shields.io/badge/-INSTALL-50fa7b?style=for-the-badge)

Python **3.10 or newer** is required for PyPI and source installs.

**PyPI (CLI/TUI):**

```bash
python -m pip install beacon-net
```

<details>
<summary><b>🟢 Prebuilt binaries (CLI and web dashboard)</b></summary>

Download a build for your platform and `SHA256SUMS.txt` from [Releases](https://github.com/y-lebid/beacon-net/releases), then verify the checksum.

```bash
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell: compare this value with the entry in SHA256SUMS.txt
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

</details>

<details>
<summary><b>🔵 Source install with the web dashboard</b></summary>

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
python -m venv .venv

# Linux / macOS
source .venv/bin/activate
python -m pip install -e ".[web]"
```

```powershell
# Windows PowerShell
.venv\Scripts\Activate.ps1
python -m pip install -e ".[web]"
```

</details>

---

![Run](https://img.shields.io/badge/-RUN-8be9fd?style=for-the-badge)

```bash
beacon                  # start the interactive monitor
beacon --interval 2     # scan every 2 seconds
beacon --top 50         # limit rows per scan
beacon --no-dns          # disable reverse DNS
beacon --history        # print SQLite history and exit
beacon --clear-history  # clear history and exit
beacon --version        # show the version
```

<details>
<summary><b>⌨️ TUI keyboard shortcuts</b></summary>

| Key | Action |
| :--- | :--- |
| `↑` / `↓` | Select a row |
| `Enter` | Open or close the socket inspector |
| `T` | Trust or untrust a process |
| `F` | Cycle the roast filter |
| `/` | Search by process, IP, or hostname |
| `Tab` or `1` / `2` / `3` | Switch between Live, History, and Whitelist |
| `Space` | Pause or resume scanning |
| `Esc` | Close the inspector, exit search, or clear the search query |
| `Q` | Quit |

</details>

**Web dashboard** (after a source install with `[web]`):

```bash
python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

---

![Privacy](https://img.shields.io/badge/-PRIVACY-bd93f9?style=for-the-badge)

- 🟪 The trust list and history are stored in `~/.beacon` (`%USERPROFILE%\.beacon` on Windows).
- 🟪 The web server binds only to `127.0.0.1` and uses a per-session token.
- 🟪 Reverse DNS runs in the background. An external WHOIS/RDAP lookup opens only when requested.

---

![Docs](https://img.shields.io/badge/-DOCS-8b949e?style=for-the-badge)

- [Roast-level rules](docs/roast-levels.md)
- [Release notes v2.1.0](docs/releases/v2.1.0.md)
- [English user guide v2.0.0rc1](docs/beacon-v2.0.0rc1-en.md)
- [Український посібник v2.0.0rc1](docs/beacon-v2.0.0rc1-uk.md)
- [CHANGELOG.md](CHANGELOG.md)

---

> [!TIP]
> Found a bug or have an idea? [Open an issue](https://github.com/y-lebid/beacon-net/issues/new). You can support the project via [Monobank](https://send.monobank.ua/jar/9pR25PQ1MV) or by starring it on [GitHub](https://github.com/y-lebid/beacon-net/stargazers).
