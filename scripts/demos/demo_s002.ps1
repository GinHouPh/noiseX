$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $repoRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
}

Write-Host "=== noiseX Slice S-002 Multi-Backend Routing & Clock-Drift Demo ===" -ForegroundColor Cyan

$demoDir = Join-Path ([System.IO.Path]::GetTempPath()) ("noisex_demo_s002_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $demoDir | Out-Null
try {
    $env:NOISEX_LOG_DIR = Join-Path $demoDir "logs"
    $env:NOISEX_CONFIG_PATH = Join-Path $demoDir "config.toml"

    # 1. Live WASAPI endpoint discovery through the real CpalAudioBackend (falls back gracefully).
    Write-Host "[1/4] Enumerating Windows audio endpoints via noisex-cli devices..."
    $devicesJson = cargo run --release -q -p noisex-cli -- devices --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli devices --json failed" }
    $devices = $devicesJson | ConvertFrom-Json
    $virtualCount = @($devices | Where-Object { $_.is_virtual_cable -eq $true }).Count
    Write-Host "      Discovered $($devices.Count) endpoints ($virtualCount Virtual Audio Cable(s) badged)."

    # 2. Feedback Loop Guard + routing validation suites (DR-001..DR-003).
    Write-Host "[2/4] Running RoutingValidator + config persistence suites..."
    cargo test -p noisex-core --test routing_validator --test config_persistence
    if ($LASTEXITCODE -ne 0) { throw "routing/config suites failed" }

    # 3. Clock-drift stability: two 60-minute simulated +-150 ppm soaks at 0 XRuns (release).
    Write-Host "[3/4] Running 60-minute +-150 ppm clock-drift soak (release)..."
    cargo test --release -p noisex-audio --test drift_stability
    if ($LASTEXITCODE -ne 0) { throw "drift_stability soak failed" }

    # 4. Bidirectional loop-guard, ASIO hybrid, hot-plug recovery, and privacy E2E suites.
    Write-Host "[4/4] Running FLOW-002/FLOW-003 + hotplug + privacy E2E suites..."
    cargo test -p noisex-core --test e2e_flow002_bidirectional_and_loop_guard --test e2e_flow003_asio_hybrid_and_dual_stereo --test hotplug_recovery --test privacy_fs_guard
    if ($LASTEXITCODE -ne 0) { throw "S-002 E2E suites failed" }
} finally {
    Remove-Item Env:NOISEX_LOG_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:NOISEX_CONFIG_PATH -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $demoDir -ErrorAction SilentlyContinue
}

Write-Host "=== Slice S-002 Routing & Clock-Drift Demo PASSED ===" -ForegroundColor Green
