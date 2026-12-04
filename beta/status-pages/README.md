# Beacon status pages beta

The standalone pause and error screens are experimental and disabled by default. The normal dashboard keeps its in-page pause behavior and does not redirect API or stream errors to the status screens.

To preview the beta from PowerShell, enable it for the server process before starting Beacon:

```powershell
$env:BEACON_STATUS_BETA = "1"
beacon --web
```

To return to the normal dashboard, stop the process and start Beacon without `BEACON_STATUS_BETA` set. The beta flag is read when the server starts.
