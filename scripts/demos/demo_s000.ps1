$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $repoRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
}

Write-Host "=== noiseX Slice S-000 Walking Skeleton Demo ===" -ForegroundColor Cyan

# 1. Spec structural check
Write-Host "[1/5] Running spec structural validator (specs.sh check --strict)..."
if (Test-Path (Join-Path $repoRoot ".git") -PathType Container) {
    bash .specs/tools/specs.sh check --strict
} elseif (Test-Path "C:\Program Files\Git\bin\bash.exe") {
    & "C:\Program Files\Git\bin\bash.exe" .specs/tools/specs.sh check --strict
} else {
    bash .specs/tools/specs.sh check --strict
}
if ($LASTEXITCODE -ne 0) { throw "specs.sh check --strict failed" }

# 2. Format & Clippy static analysis
Write-Host "[2/5] Running cargo fmt & cargo clippy (-D warnings)..."
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt check failed" }
cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }

# 3. Workspace unit + E2E smoke tests
Write-Host "[3/5] Running cargo test --workspace..."
cargo test --workspace
if ($LASTEXITCODE -ne 0) { throw "cargo test --workspace failed" }

# 4. Isolated temp config + noisex-cli devices --json round-trip
Write-Host "[4/5] Running noisex-cli devices --json against isolated config.toml..."
$demoDir = Join-Path ([System.IO.Path]::GetTempPath()) ("noisex_demo_s000_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $demoDir | Out-Null
try {
    $env:NOISEX_CONFIG_PATH = Join-Path $demoDir "config.toml"
    $env:NOISEX_LOG_DIR = Join-Path $demoDir "logs"
    $jsonOut = cargo run -q -p noisex-cli -- devices --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli devices --json failed" }

    $devices = $jsonOut | ConvertFrom-Json
    if ($devices.Count -lt 1) {
        throw "Expected at least 1 audio endpoint in JSON output"
    }
    if (-not (Test-Path $env:NOISEX_CONFIG_PATH)) {
        throw "Expected first-run config.toml to be created at $env:NOISEX_CONFIG_PATH"
    }
    $virtualCount = @($devices | Where-Object { $_.is_virtual_cable -eq $true }).Count
    Write-Host "[5/5] Discovered $($devices.Count) endpoints ($virtualCount Virtual Audio Cable(s)); seeded config.toml verified." -ForegroundColor Green
} finally {
    Remove-Item Env:NOISEX_CONFIG_PATH -ErrorAction SilentlyContinue
    Remove-Item Env:NOISEX_LOG_DIR -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $demoDir -ErrorAction SilentlyContinue
}

Write-Host "=== Slice S-000 Walking Skeleton Demo PASSED ===" -ForegroundColor Green
