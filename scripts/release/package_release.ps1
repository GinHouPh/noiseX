# Reproducible portable-ZIP packaging for noiseX releases (`CR-007` item 2).
#
# Builds the `noisex-app` release binary, stages it with README.md, and emits:
#   <target>/dist/noiseX-<version>-x86_64-pc-windows-msvc.zip
#   <target>/dist/noiseX-<version>-x86_64-pc-windows-msvc.zip.sha256
#
# The workspace version is derived from `[workspace.package]` in Cargo.toml
# unless -Version is given. The script asserts the exe-size budget (< 25 MB).
#
# This script NEVER publishes: tagging and GitHub Releases are human-gated
# (see .specs/state/change_requests.md CR-007 decision).

param(
    [string]$Version = "",
    [string]$TargetDir = ""
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot) # scripts/release -> scripts -> repo

if (-not $Version) {
    $cargoLines = Get-Content (Join-Path $repoRoot "Cargo.toml")
    $sectionIdx = -1
    for ($i = 0; $i -lt $cargoLines.Count; $i++) {
        if ($cargoLines[$i] -match '^\[workspace\.package\]') { $sectionIdx = $i; break }
    }
    if ($sectionIdx -lt 0) { throw "Cargo.toml has no [workspace.package] section" }
    for ($i = $sectionIdx + 1; $i -lt $cargoLines.Count; $i++) {
        if ($cargoLines[$i] -match '^\[') { break }
        if ($cargoLines[$i] -match '^version\s*=\s*"([^"]+)"') { $Version = $Matches[1]; break }
    }
}
if (-not $Version) { throw "unable to derive workspace version from Cargo.toml" }

if (-not $TargetDir) {
    $TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repoRoot "target" }
}

Push-Location $repoRoot
try {
    cargo build --release -p noisex-app
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}
finally {
    Pop-Location
}

$exe = Join-Path $TargetDir "release\noiseX.exe"
if (-not (Test-Path $exe)) { throw "release binary not found at $exe" }

$exeBytes = (Get-Item $exe).Length
$sizeBudget = 26214400 # 25 MB
if ($exeBytes -ge $sizeBudget) {
    throw "noiseX.exe is $exeBytes bytes; budget is < $sizeBudget bytes (25 MB)"
}

$name = "noiseX-$Version-x86_64-pc-windows-msvc"
$distDir = Join-Path $TargetDir "dist"
$stage = Join-Path $distDir $name
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $exe (Join-Path $stage "noiseX.exe") -Force
Copy-Item (Join-Path $repoRoot "README.md") $stage -Force

$zip = Join-Path $distDir "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal

$hash = (Get-FileHash -Path $zip -Algorithm SHA256).Hash
Set-Content -Path (Join-Path $distDir "$name.zip.sha256") -Value "$hash  $name.zip" -Encoding ascii

$zipBytes = (Get-Item $zip).Length
Write-Host "=== noiseX $Version portable ZIP packaged ==="
Write-Host "EXE:    noiseX.exe ($exeBytes bytes; budget < $sizeBudget)"
Write-Host "ZIP:    $zip ($zipBytes bytes)"
Write-Host "SHA256: $hash"
exit 0
