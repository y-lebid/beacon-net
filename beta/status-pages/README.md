# 🧪 Beacon status pages (experimental)

Standalone pause and error pages are an opt-in preview. They are disabled by default; the normal dashboard keeps its in-page pause behavior and does not redirect API or stream errors to these pages.

## Preview

Install Beacon from a source checkout with the `[web]` extra:

```bash
python -m pip install -e ".[web]"
```

Start the web dashboard with the beta flag enabled for that process:

```bash
# Linux / macOS
BEACON_STATUS_BETA=1 python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

```powershell
# Windows PowerShell
$env:BEACON_STATUS_BETA = "1"
python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

The flag is read when the server starts. To return to the normal dashboard, stop the server and start it again without `BEACON_STATUS_BETA` set.
