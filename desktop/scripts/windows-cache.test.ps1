# Exercise a real upgrade without clearing WebView2's cache or browser preferences.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$LegacyApp,
    [Parameter(Mandatory = $true)][string]$UpdatedApp,
    [string]$LegacyVersion = '0.1.7',
    [string]$UpdatedVersion = '0.1.8'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$desktopRoot = Split-Path -Parent $PSScriptRoot
$repoRoot = Split-Path -Parent $desktopRoot
$legacyRoot = (Resolve-Path -LiteralPath $LegacyApp).Path
$updatedRoot = (Resolve-Path -LiteralPath $UpdatedApp).Path
foreach ($root in @($legacyRoot, $updatedRoot)) {
    if (-not (Test-Path -LiteralPath (Join-Path $root 'lilt-desktop.exe') -PathType Leaf)) {
        throw "Missing desktop executable in $root"
    }
}
if (Get-NetTCPConnection -LocalPort 17988,19228 -State Listen -ErrorAction SilentlyContinue) {
    throw 'The scratch cache-test ports 17988 and 19228 must be free.'
}
$fixture = Join-Path $desktopRoot ('target/windows-cache-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $fixture -Force | Out-Null
$fixture = (Resolve-Path -LiteralPath $fixture).Path
if (-not $fixture.StartsWith($desktopRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'The cache-test fixture must stay inside desktop.'
}
$legacyCopy = Join-Path $fixture 'legacy app'
Copy-Item -LiteralPath $legacyRoot -Destination $legacyCopy -Recurse
$env:LILT_DATA_DIR = Join-Path $fixture 'data'
$env:LILT_BIND = '127.0.0.1:17988'
$env:LILT_DESKTOP_CDP = 'http://127.0.0.1:19228'
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=19228'

function Invoke-CacheStage {
    param([string]$AppRoot, [string]$Mode, [string]$Version)
    $app = Start-Process -FilePath (Join-Path $AppRoot 'lilt-desktop.exe') -WorkingDirectory $AppRoot -WindowStyle Hidden -PassThru
    try {
        $ready = $false
        for ($attempt = 0; $attempt -lt 40; $attempt++) {
            try {
                $pages = Invoke-RestMethod 'http://127.0.0.1:19228/json/list' -TimeoutSec 1
                if ($pages | Where-Object { $_.url -like 'http://127.0.0.1:17988/*' }) { $ready = $true; break }
            } catch {}
            Start-Sleep -Milliseconds 500
        }
        if (-not $ready) { throw 'The scratch window did not load its local server.' }
        Push-Location $repoRoot
        try {
            node (Join-Path $PSScriptRoot 'windows-cache.mjs') $Mode $Version (Join-Path $fixture 'evidence')
            if ($LASTEXITCODE -ne 0) { throw "Cache regression failed at $Mode." }
        } finally { Pop-Location }
    } finally {
        $app.Refresh()
        if (-not $app.HasExited) {
            $null = $app.CloseMainWindow()
            if (-not $app.WaitForExit(10000)) { Stop-Process -Id $app.Id; $app.WaitForExit() }
        }
        Start-Sleep -Seconds 2
        if (Get-NetTCPConnection -LocalPort 17988,19228 -State Listen -ErrorAction SilentlyContinue) {
            throw 'A scratch listener remained after closing the app.'
        }
    }
}

# Old servers had no explicit cache policy. An old Last-Modified date makes their entry fresh
# long enough to reproduce the retained-profile bug, instead of relying on a timing accident.
$legacyIndex = Join-Path $legacyCopy 'runtime/web/index.html'
(Get-Item -LiteralPath $legacyIndex).LastWriteTimeUtc = [DateTime]::UtcNow.AddDays(-30)
Invoke-CacheStage $legacyCopy 'prime' $LegacyVersion
[IO.File]::WriteAllText($legacyIndex, '<!doctype html><title>Lilt</title><h1>fresh-entry-probe</h1>')
Invoke-CacheStage $legacyCopy 'stale' $LegacyVersion
Invoke-CacheStage $updatedRoot 'verify' $UpdatedVersion
Write-Output "PASS retained WebView2 cache upgrade. Evidence: $fixture"
