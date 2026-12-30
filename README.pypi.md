# Beacon CLI

<p align="center">
  <img src="https://raw.githubusercontent.com/y-lebid/beacon-net/master/assets/beacon-banner.png" alt="Beacon — outbound network visibility" width="100%">
</p>

Beacon CLI is a local terminal tool for outbound network visibility. It shows active outbound connections by process, destination, port, and connection state.

## Install

Recommended (isolated CLI install with `pipx`):

```console
pipx install beacon-net
beacon
```

Or install with `pip`:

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

## One-shot & JSON

Use Beacon non-interactively in scripts or quick checks:

```console
beacon --once
beacon --once --suspicious
beacon --json
beacon --history --json
```

## Terminal interface

Beacon CLI runs a Flagship Studio Dark terminal UI with live trace sparkline, signal filters, reverse DNS, and instant trust rules. Press `E` in the live terminal view to switch to the native **Rust** engine (or back to **Python**) on the fly — Beacon rescans immediately with the selected engine.

![Beacon Terminal — Live Radar TUI (press E to switch to the Rust engine)](https://raw.githubusercontent.com/y-lebid/beacon-net/master/assets/terminal.png)

## Local data

The trust list and connection history are stored under `~/.beacon` (on Windows, `%USERPROFILE%\.beacon`). Beacon observes socket metadata; it does not block network traffic.

## Source and links

- [English README](https://github.com/y-lebid/beacon-net/blob/master/README.md)
- [Ukrainian README](https://github.com/y-lebid/beacon-net/blob/master/README.uk.md)
- [GitHub Releases](https://github.com/y-lebid/beacon-net/releases)
- [License](https://github.com/y-lebid/beacon-net/blob/master/LICENSE)
