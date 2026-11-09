# scripts/release-fork.ps1 — Publish a tcmux fork release (build, pack, GitHub Release, Scoop manifest)
# Usage: pwsh -NoProfile -File scripts/release-fork.ps1 -Version 3.4.0-fork.2
# Details: docs/agent-records/fork-release.md

param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$BucketDir = "E:/tools/scoop-bucket",
    [string]$Repo = "Edemilorhea/psmux",
    [string]$Branch = "selfdev"
)

$ErrorActionPreference = "Stop"
$repoDir = Split-Path -Parent $PSScriptRoot
$tag = "v$Version"
$manifest = Join-Path $BucketDir "bucket/tcmux.json"

function Run([string]$what, [scriptblock]$cmd) {
    Write-Host "==> $what"
    & $cmd
    if ($LASTEXITCODE -ne 0) { throw "$what failed (exit $LASTEXITCODE)" }
}

if ($Version -notmatch '^\d+\.\d+\.\d+-fork\.\d+$') { throw "Version must look like 3.4.0-fork.2" }
if (-not (Test-Path $manifest)) { throw "$manifest not found. Clone Edemilorhea/scoop-bucket to $BucketDir." }

Set-Location $repoDir
if ((git branch --show-current) -ne $Branch) { throw "Not on branch $Branch." }
if (git status --porcelain --untracked-files=no) { throw "Tracked files have uncommitted changes. Commit them first." }
if (git ls-remote --tags fork "refs/tags/$tag") { throw "Tag $tag already exists on fork. Use the next -fork.N." }
if (git -C $BucketDir status --porcelain --untracked-files=no) { throw "Bucket has uncommitted changes." }

Run "git push fork $Branch" { git push fork $Branch }
Run "cargo build --release" { cargo build --release }
Run "pack-fork.ps1" { pwsh -NoProfile -File "$PSScriptRoot/pack-fork.ps1" -Version $Version }

$zip = Join-Path $repoDir "target/dist/psmux-fork-$Version-x64.zip"
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()

Run "gh release create $tag" {
    gh release create $tag $zip --repo $Repo --target $Branch --title "tcmux $Version" --notes "psmux fork $Version (bundled ConPTY). Install: scoop install edemilorhea/tcmux"
}

$remote = gh release view $tag --repo $Repo --json assets -q '.assets[0].digest'
if ($remote -ne "sha256:$hash") { throw "Uploaded zip digest $remote does not match local sha256:$hash. Manifest NOT updated." }

$json = [IO.File]::ReadAllText($manifest)
$json = $json -replace '"version":\s*"[^"]*"', "`"version`": `"$Version`""
$json = $json -replace '"url":\s*"[^"]*"', "`"url`": `"https://github.com/$Repo/releases/download/$tag/psmux-fork-$Version-x64.zip`""
$json = $json -replace '"hash":\s*"[^"]*"', "`"hash`": `"$hash`""
[IO.File]::WriteAllText($manifest, $json, (New-Object Text.UTF8Encoding $false))

Run "bucket commit" { git -C $BucketDir commit -am "tcmux $Version" }
Run "bucket push" { git -C $BucketDir push }

Write-Host "Done. On each machine: scoop update; scoop update tcmux"
