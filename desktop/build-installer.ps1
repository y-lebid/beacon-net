param(
    [switch]$Install,
    [switch]$LaunchAfterInstall
)

$ErrorActionPreference = "Stop"

foreach ($command in @("cargo", "trunk")) {
    if (-not (Get-Command $command -ErrorAction SilentlyContinue)) {
        throw "$command was not found. Install Rust (`wasm32-unknown-unknown` target), `trunk`, and `tauri-cli`, then reopen PowerShell."
    }
}

$desktopDir = $PSScriptRoot

Push-Location $desktopDir
try {
    Write-Host "Building Beacon Desktop Windows installer (100% Rust)..." -ForegroundColor Cyan
    cargo tauri build --bundles nsis
    if ($LASTEXITCODE -ne 0) { throw "Tauri build failed with exit code $LASTEXITCODE." }
}
finally {
    Pop-Location
}

$bundleDir = Join-Path $desktopDir "target\release\bundle\nsis"
$installer = Get-ChildItem -LiteralPath $bundleDir -Filter "*-setup.exe" -File |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

if (-not $installer) {
    throw "Build finished, but no NSIS setup executable was found in $bundleDir."
}

Write-Host "Installer created: $($installer.FullName)" -ForegroundColor Green
if ($Install) {
    Start-Process -FilePath $installer.FullName -Wait
}

if ($LaunchAfterInstall) {
    if (-not $Install) {
        throw "Use -Install with -LaunchAfterInstall so the shortcut is tested after setup."
    }

    $desktopPath = [Environment]::GetFolderPath("Desktop")
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = Get-ChildItem -LiteralPath $desktopPath -Filter "*.lnk" -File |
        ForEach-Object { $shell.CreateShortcut($_.FullName) } |
        Where-Object { (Split-Path -Leaf $_.TargetPath) -ieq "beacon-desktop.exe" } |
        Select-Object -First 1
    if (-not $shortcut) {
        throw "No Beacon desktop shortcut was found. Select the desktop shortcut option in the NSIS installer, then rerun this script with -Install -LaunchAfterInstall."
    }
    if (-not (Test-Path -LiteralPath $shortcut.TargetPath)) {
        throw "The desktop shortcut target does not exist: $($shortcut.TargetPath)"
    }
    Start-Process -FilePath $shortcut.TargetPath -WorkingDirectory (Split-Path -Parent $shortcut.TargetPath)
}
