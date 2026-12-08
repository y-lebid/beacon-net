# 🥓 Beacon CLI

<p align="left">
  <img src="https://raw.githubusercontent.com/y-lebid/beacon-net/master/assets/beacon-net-social-preview-v2.1.0.jpeg" alt="Beacon — Outbound Network Telemetry" width="100%">
</p>

**See which processes are making outbound connections.**

Beacon is a local terminal monitor for outbound network activity. It shows processes, public remote targets, ports, socket states, and `roast` classifications, then keeps observations in a local SQLite history.

[![PyPI](https://img.shields.io/pypi/v/beacon-net?label=PyPI&color=8be9fd)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=bd93f9)](https://github.com/y-lebid/beacon-net/blob/master/LICENSE)

[English README](https://github.com/y-lebid/beacon-net/blob/master/README.md) · [Український README](https://github.com/y-lebid/beacon-net/blob/master/README.uk.md)

> **Note:** The PyPI package contains the terminal CLI/TUI only. It does not install the web dashboard or its dependencies. The web dashboard is available from a source install with the `[web]` extra or in release binaries.

## Features

- Live view of outbound connections by process, PID, remote host, port, and socket state.
- Grouping of repeated sockets to the same target.
- Background reverse DNS with caching.
- SQLite history with `NEW` markers for first-seen targets.
- Process trust controls and `RAW`, `SIZZLING`, `CRISPY`, and `BURNT` classifications.

### Roast levels

| Level | Condition | Meaning |
| :--- | :--- | :--- |
| `BURNT` | Untrusted process, `ESTABLISHED` | Active external connection outside the trust list |
| `CRISPY` | Trusted process, non-standard port, `ESTABLISHED` | Trusted process using an unusual port |
| `SIZZLING` | Trusted process, port `80` / `443` / `53`, `ESTABLISHED` | Typical web or DNS activity |
| `RAW` | Socket state is not `ESTABLISHED` | A transient, pending, or lingering socket state |

Roast levels are heuristics, not malware verdicts. See the [classification rules](https://github.com/y-lebid/beacon-net/blob/master/docs/roast-levels.md).

## Install

Python **3.10 or newer** is required.

```bash
python -m pip install beacon-net
```

## Run

```bash
beacon                  # start the interactive monitor
beacon --interval 2     # scan every 2 seconds
beacon --top 50         # limit rows per scan
beacon --no-dns          # disable reverse DNS
beacon --history        # print SQLite history and exit
beacon --clear-history  # clear history and exit
beacon --version        # show the version
```

### TUI keyboard shortcuts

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

## Data and privacy

The trust list and history are stored locally under `~/.beacon` (`%USERPROFILE%\.beacon` on Windows). The PyPI CLI does not start the web server or make external WHOIS/RDAP lookups.

For source installation, binaries, full documentation, and release notes, see the [English README](https://github.com/y-lebid/beacon-net/blob/master/README.md) or [GitHub Releases](https://github.com/y-lebid/beacon-net/releases).
