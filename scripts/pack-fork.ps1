# scripts/pack-fork.ps1 — Package the fork build for Scoop (psmux + bundled ConPTY)
# Usage: .\scripts\pack-fork.ps1 -Version 3.4.0-fork.1
# Run `cargo build --release` first. Output: target/dist/psmux-fork-<Version>-x64.zip

param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$ConptyVersion = "1.25.260930003"
)

$ErrorActionPreference = "Stop"
$repoDir = Split-Path -Parent $PSScriptRoot
$release = Join-Path $repoDir "target/release"
$dist = Join-Path $repoDir "target/dist"
$stage = Join-Path $dist "stage"

foreach ($n in "psmux", "pmux", "tmux") {
    if (-not (Test-Path "$release/$n.exe")) { throw "$release/$n.exe missing. Run cargo build --release first." }
}

Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$stage/conpty" | Out-Null

$pkg = Join-Path $dist "conpty-$ConptyVersion"
if (-not (Test-Path "$pkg/runtimes/win-x64/native/conpty.dll")) {
    New-Item -ItemType Directory -Force $pkg | Out-Null
    $url = "https://api.nuget.org/v3-flatcontainer/microsoft.windows.console.conpty/$ConptyVersion/microsoft.windows.console.conpty.$ConptyVersion.nupkg"
    Invoke-WebRequest $url -OutFile "$pkg.zip"
    Expand-Archive "$pkg.zip" $pkg -Force
}

foreach ($n in "psmux", "pmux", "tmux") { Copy-Item "$release/$n.exe" $stage }
Copy-Item "$pkg/runtimes/win-x64/native/conpty.dll" "$stage/conpty"
Copy-Item "$pkg/build/native/runtimes/x64/OpenConsole.exe" "$stage/conpty"

$zip = Join-Path $dist "psmux-fork-$Version-x64.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path "$stage/*" -DestinationPath $zip
Remove-Item $stage -Recurse -Force

$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
Write-Host "zip : $zip"
Write-Host "sha : $hash"
