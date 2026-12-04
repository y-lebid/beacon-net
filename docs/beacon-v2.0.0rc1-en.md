# Beacon 2.0.0rc1
## User guide

**Release Candidate 1 · December 2026**

Beacon is a local network monitor for inspecting outbound connections by process. This guide describes the `2.0.0rc1` pre-release. It is intended for local use on a computer you control.

![Beacon live dashboard with remote endpoint values blurred](../assets/web-dashboard.png)
*Live dashboard screenshot; remote endpoint values have been blurred.*

## 1. What Beacon shows

Beacon scans internet-facing IPv4 and IPv6 sockets and groups duplicate connections by process and remote endpoint. Each row can include the process name and PID, executable path, remote hostname or IP and port, local port values, socket state, socket count, provider label, and roast level.

The terminal interface provides a compact live view. The optional web interface adds a live dashboard, connection history, whitelist controls, filters, and a details panel. Both interfaces use the shared monitor and classification rules.

## 2. Installation

Python 3.10 or newer is required for a source installation. Clone the repository and select the release-candidate tag:

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
git checkout v2.0.0rc1
python -m venv .venv
```

Activate the virtual environment and install the web extra:

```bash
# Linux / macOS
source .venv/bin/activate

# Windows PowerShell
.venv\Scripts\Activate.ps1

python -m pip install -e ".[web]"
```

The web extra installs FastAPI, Uvicorn, and Jinja. Release binaries, when published, bundle the runtime dependencies.

## 3. Starting Beacon

Run the terminal monitor:

```bash
beacon
```

Run the local web dashboard:

```bash
beacon --web
```

The web server listens on `127.0.0.1:8765` by default and opens the dashboard in a browser. Change the port or scan interval with:

```bash
beacon --web --port 9000
beacon --interval 2
```

Use `Ctrl+C` in the terminal to stop the process.

## 4. Dashboard details

The live dashboard refreshes connection data over a local WebSocket. The summary cards, roast distribution, process list, filters, and history view update from the same scan results.

Select a connection row to inspect additional details, including the process executable path, local port, and first-seen timestamp when available in the local history database. The details panel can copy the IP address or open an external WHOIS/RDAP lookup. The lookup opens only after the user selects it.

The pause control pauses the dashboard presentation; it does not stop the background scan or history recording. Use the control again to resume the live view.

### Connection history

The history view records the first and most recent observation and an accumulated socket observation count for each process, remote IP, and remote port. The count is derived from socket counts on each scan. It is not a count of unique TCP sessions.

The local API includes authenticated routes for history and whitelist actions. The session token is generated for each server run and is used by the dashboard for API and WebSocket access. The web server binds to loopback rather than a public network interface.

## 5. Roast levels

Classification is based on connection state, process trust, and remote port:

| Level | Meaning |
| --- | --- |
| `RAW` | The socket is not `ESTABLISHED`. |
| `BURNT` | The socket is established, but its process is not trusted. |
| `CRISPY` | The process is trusted and the remote port is not 80, 443, or 53. |
| `SIZZLING` | The process is trusted and the remote port is 80, 443, or 53. |

These labels are a display policy, not a malware verdict. See [roast-level details](roast-levels.md).

## 6. Process trust

Trust is matched by process name, case-insensitively. The dashboard provides trust and untrust actions. From the terminal, inspect or update the list with:

```bash
beacon --whitelist
beacon --trust ExampleApp.exe
```

The list is stored in `~/.beacon/whitelist.json` (Windows: `%USERPROFILE%\.beacon\whitelist.json`). Trust only processes you recognize.

## 7. Reverse DNS and provider labels

Beacon requests PTR records in the background, using a bounded cache so DNS does not block a scan. Results may appear after the initial IP-only display. Successful results are cached for a limited period; failed lookups are retried after a shorter period.

Recognized hostname suffixes can be labeled Google, Cloudflare, Discord, or Microsoft. This is a best-effort match against the resolved hostname. DNS may return no name, a name unrelated to the service you expect, or a result supplied by the local resolver. A provider label does not prove that a host is safe or owned by that provider.

## 8. CLI reference

```text
beacon [-h] [--version] [-i INTERVAL] [--web] [--port PORT]
       [--trust PROCESS] [--whitelist] [--history] [--suspicious] [--limit N]
```

| Option | Description |
| --- | --- |
| `--version` | Print the installed version. |
| `-i`, `--interval` | Scan refresh interval in seconds; default `1.0`. |
| `--web` | Start the local web dashboard. |
| `--port` | Web server port; default `8765`. |
| `--trust PROCESS` | Add a process name to the trusted list. |
| `--whitelist` | Show whitelist path and entries. |
| `--history` | Print recent history records. |
| `--suspicious` | Show only `BURNT` and `CRISPY` records with `--history`. |
| `--limit N` | Maximum history rows; default `30`. |

Examples:

```bash
beacon --version
beacon --history --limit 100
beacon --history --suspicious
```

## 9. Local data and permissions

Beacon stores configuration and history under `~/.beacon` (Windows: `%USERPROFILE%\.beacon`). The history database is `history.db`; the whitelist is `whitelist.json`.

On POSIX systems Beacon applies owner-only permissions to protected directories and files and rejects symlinks at protected paths. On Windows, file access follows the user's permissions and directory ACLs. History remains local unless you explicitly open the external WHOIS/RDAP action.

Inspecting sockets owned by protected processes may require elevated permissions. If the operating system does not reveal process details, Beacon may show a restricted or unknown process. Run with only the permissions needed for your environment.

## 10. Experimental status screens

The independent pause/error status screens are an experimental beta and are disabled by default. The standard dashboard keeps its normal in-page pause behavior. To preview the status beta in PowerShell:

```powershell
$env:BEACON_STATUS_BETA = "1"
beacon --web
```

The environment variable is read when Beacon starts. Stop the process and start it without the variable to return to the normal mode. See [beta notes](../beta/status-pages/README.md).

## 11. Release-candidate note

`2.0.0rc1` is a pre-release, not the final `2.0.0` release. APIs, screens, and release assets may change before the final version. Use the matching `v2.0.0rc1` tag when checking out this source revision.

## Further reading

- [English README](../README.md)
- [Український README](../README.uk.md)
- [Changelog](../CHANGELOG.md)
