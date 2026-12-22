<p align="center">
  <img src="https://raw.githubusercontent.com/y-lebid/beacon-net/master/assets/beacon-banner.png" alt="Beacon — outbound network visibility" width="100%">
</p>

<p align="center">See what your applications connect to.</p>

<p align="center">
  <a href="README.uk.md">Українська</a> · Python and Rust · Windows and Linux
</p>

---

Beacon is a local network visibility tool. It shows outbound connections by process, destination, port, and connection state, with a terminal interface designed for quick inspection.

## Project direction

Beacon 2.2 is being shaped around two distinct ways to use the project:

| Product | Direction |
| --- | --- |
| **Terminal package** | Install with `pip`. Python provides the CLI and shared monitoring logic; users can choose the Python or Rust scanning engine when the Rust extension is available. |
| **Desktop application** | A separate Rust application with its own visual design, distributed as a regular installer or a portable build. It is intended to run without a separately installed runtime or third-party libraries. |

The desktop application and its distribution are planned work. The repository currently contains the terminal application and native Rust scanner sources; the standalone desktop app is not yet available.

## How the terminal app is organized

```mermaid
flowchart LR
    User[User] --> CLI[Beacon terminal CLI]
    CLI --> Select{Select scanner engine}
    Select -->|Python| Py[Python scanner]
    Select -->|Rust, when built| Rs[Rust native scanner]
    Py --> Core[Shared monitoring and signal classification]
    Rs --> Core
    Core --> View[Terminal view]
    Core --> History[Local connection history]
```

The Rust scanner is an optional native extension. If it is not installed, `--engine auto` uses Python. Requesting `--engine rust` without the extension reports an error.

## Install

```console
python -m pip install beacon-net
```

Run the interactive terminal interface:

```console
beacon
```

Select an engine explicitly:

```console
beacon --engine python
beacon --engine rust
```

`auto` is the default. It prefers the Rust extension when available and otherwise uses Python. The PyPI package currently provides the Python engine; Rust engine availability depends on installing a compatible native extension.

Useful commands:

```console
beacon --help
beacon --version
beacon --history
beacon --trust ExampleApp.exe
```

The live terminal view supports connection search, signal filters, process trust controls, and a local history view. Use the on-screen key hints to navigate.

## Local data

Beacon stores its trust list and connection history under `~/.beacon` (on Windows, `%USERPROFILE%\.beacon`). The scanner observes local socket metadata; it does not block network traffic.

Signal labels are visibility hints based on process trust, destination port, and connection state. They are not malware verdicts.

## Development

```console
python -m pip install -e ".[dev]"
```

The native scanner sources are in [`native/rust`](native/rust). Build details and supported platform behavior are documented alongside the Rust crate.

## License

Beacon is distributed under the MIT License. See [LICENSE](LICENSE).
