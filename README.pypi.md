# Beacon CLI

Beacon is a terminal network monitor that shows outbound internet connections grouped by process and remote target.

The `beacon-net` PyPI package contains the terminal CLI only. It does not install the web dashboard or its dependencies. The web dashboard is available from the [source repository](https://github.com/y-lebid/beacon-net) with the optional `web` dependencies, or in the standalone GitHub release binaries.

## Install

```bash
python -m pip install beacon-net
```

Python 3.10 or newer is required.

## Use

Start the live monitor:

```bash
beacon
```

Useful commands:

```bash
beacon --version
beacon --whitelist
beacon --trust ExampleApp.exe
beacon --history --limit 100
beacon --history --suspicious
```

The monitor groups outbound sockets by process and destination, resolves reverse DNS in the background, classifies connections by socket state and trust policy, and stores observations in a local SQLite database.

The whitelist and history are stored under `~/.beacon` (`%USERPROFILE%\.beacon` on Windows). On POSIX systems, Beacon restricts access to protected files and directories to the current user.

See the [English README](https://github.com/y-lebid/beacon-net/blob/master/README.md), [Український README](https://github.com/y-lebid/beacon-net/blob/master/README.uk.md), and [release page](https://github.com/y-lebid/beacon-net/releases) for more information.
