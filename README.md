<h1 align="center">
  <img src="assets/beacon-banner.png" alt="Beacon — outbound network visibility" width="100%">
</h1>

<p align="center">
  <a href="#download"><b>Download</b></a>
  &nbsp;·&nbsp;
  <a href="#engine-switch">Engine switch</a>
  &nbsp;·&nbsp;
  <a href="#benchmark">Benchmark</a>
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

Install the terminal package from PyPI:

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

## Engine switch

Press `E` in the live terminal view to switch between Python and Rust during a session. Beacon scans immediately with the selected engine. Rust must be available as a native extension.

![Beacon terminal switching between Python and Rust engines; IP addresses are hidden](assets/engine-switch-python-rust.gif)

## Benchmark

On one Windows machine, `NetworkMonitor.scan()` was measured over 30 alternating runs per engine after one warm-up scan, with reverse DNS disabled. Both engines returned the same 25 rows. Median scan time was **1.705 ms for Python** and **0.963 ms for Rust** (1.77× faster in this local sample). Results vary with the machine and current socket load.

![Local Beacon scan benchmark: Python 1.705 ms, Rust 0.963 ms median](assets/engine-benchmark.png)

## Desktop application

Beacon is moving toward two separate products. The terminal package uses Python with selectable Python and Rust scanner engines. A separate desktop application is planned in Rust, with its own visual design and regular installer or portable distribution. It is not available yet.

## Local data

The trust list and connection history are stored under `~/.beacon` (on Windows, `%USERPROFILE%\.beacon`). Beacon observes socket metadata; it does not block network traffic. Signal labels are visibility hints, not malware verdicts.

## Build

```console
python -m pip install -e ".[dev]"
```

Native Rust scanner sources are in [`native/rust`](native/rust). For available CLI options, run `beacon --help`.

## License

MIT. See [LICENSE](LICENSE).
