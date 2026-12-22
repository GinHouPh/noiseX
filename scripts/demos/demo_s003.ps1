$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $repoRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
}

Write-Host "=== noiseX Slice S-003 Full MVP Release-Candidate Demo & NFR Scorecard ===" -ForegroundColor Cyan

# 0. README gate (TASK-020 tests-first): the VB-Cable quickstart must exist and cover
#    outbound, inbound, and bidirectional setups before anything else runs.
Write-Host "[0/7] Asserting README.md VB-Cable quickstart..."
$readmePath = Join-Path $repoRoot "README.md"
if (-not (Test-Path $readmePath)) { throw "README.md missing at $readmePath" }
$readme = Get-Content $readmePath -Raw
foreach ($needle in @("Outbound", "Inbound", "Bidirectional", "VB-Cable", "Test Mic")) {
    if ($readme -notmatch [regex]::Escape($needle)) { throw "README.md missing required section content: $needle" }
}
Write-Host "      README.md present with Outbound/Inbound/Bidirectional sections."

$demoDir = Join-Path ([System.IO.Path]::GetTempPath()) ("noisex_demo_s003_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $demoDir | Out-Null
$benchReports = $null
$reductions = @{}
$exeSizeMb = $null
try {
    $env:NOISEX_LOG_DIR = Join-Path $demoDir "logs"
    $env:NOISEX_CONFIG_PATH = Join-Path $demoDir "config.toml"

    # 1. Lint / format / license gates (canonical commands, infrastructure.md).
    Write-Host "[1/7] cargo fmt --check && clippy -D warnings && cargo deny..."
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt check failed" }
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }
    if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
        cargo deny check advisories bans licenses sources
        if ($LASTEXITCODE -ne 0) { throw "cargo deny check failed" }
    } else {
        Write-Host "      WARNING: cargo-deny not on PATH, skipping license/advisory gate" -ForegroundColor Yellow
    }

    # 2. Full workspace test suite: FLOW-001..FLOW-005 E2E + every NFR/domain suite.
    Write-Host "[2/7] cargo test --workspace (FLOW-001..FLOW-005 + NFR suites)..."
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test --workspace failed" }

    # 3. Release RTF + latency budget gate (NFR-001 / NFR-004, OBJ-001 / OBJ-004).
    Write-Host "[3/7] Release bench --profile both --assert-budgets..."
    $benchJson = cargo run --release -q -p noisex-cli -- bench --profile both --channels 1 --duration-secs 10 --assert-budgets --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli bench --assert-budgets failed" }
    $benchReports = $benchJson | ConvertFrom-Json
    foreach ($rep in $benchReports) {
        Write-Host "      [$($rep.profile)] rtf=$($rep.rtf) (<= $($rep.target_rtf)) latency=$($rep.estimated_latency_ms) ms (<= $($rep.target_latency_ms) ms) zero_nans=$($rep.zero_nans) passed=$($rep.passed)"
        if (-not $rep.passed) { throw "Budget assertion failed for profile $($rep.profile)" }
    }

    # 4. Noise-reduction quality gate on the committed fixture (NFR-003, OBJ-003).
    Write-Host "[4/7] Processing noisy fixture Eco + Max (>= 18 dB, peak <= -0.1 dBFS)..."

    $fixture47 = Join-Path $repoRoot "tests\fixtures\noisy_speech_48k_mono.wav"
    if (-not (Test-Path $fixture47)) { throw "Missing committed fixture: $fixture47" }
    foreach ($profile in @("eco", "max")) {
        $outWav = Join-Path $demoDir "clean_${profile}.wav"
        $jsonOut = cargo run --release -q -p noisex-cli -- process --input $fixture47 --output $outWav --profile $profile --strength 1.0 --gate-dbfs -45.0 --json
        if ($LASTEXITCODE -ne 0) { throw "noisex-cli process failed for profile $profile" }
        $rep = $jsonOut | ConvertFrom-Json
        $reductions[$profile] = $rep.noise_floor_reduction_db
        Write-Host "      [$profile] noise_reduction=$($rep.noise_floor_reduction_db) dB peak=$($rep.peak_dbfs) dBFS"
        if ($rep.noise_floor_reduction_db -lt 18.0) { throw "NFR-003 violated for $profile`: reduction $($rep.noise_floor_reduction_db) dB < 18.0 dB" }
        if ($rep.peak_dbfs -gt -0.099) { throw "Peak ceiling violated for $profile`: $($rep.peak_dbfs) dBFS" }
    }

    # 5. Live endpoint discovery smoke (real CpalAudioBackend; 0 cables is a valid result).
    Write-Host "[5/7] Enumerating Windows audio endpoints via noisex-cli devices..."
    $devicesJson = cargo run --release -q -p noisex-cli -- devices --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli devices --json failed" }
    $devices = $devicesJson | ConvertFrom-Json
    $virtualCount = @($devices | Where-Object { $_.is_virtual_cable -eq $true }).Count
    Write-Host "      Discovered $($devices.Count) endpoints ($virtualCount Virtual Audio Cable(s) badged)."

    # 6. Release binary size gate (NFR-012: noiseX.exe < 25 MB, OBJ-004).
    Write-Host "[6/7] Building release binaries and checking noiseX.exe size (< 25 MB)..."
    cargo build --release -p noisex-app -p noisex-cli
    if ($LASTEXITCODE -ne 0) { throw "release build failed" }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repoRoot "target" }
    $exePath = Join-Path $targetDir "release\noiseX.exe"
    if (-not (Test-Path $exePath)) { throw "noiseX.exe not found at $exePath" }
    $exeSizeMb = [math]::Round((Get-Item $exePath).Length / 1MB, 2)
    Write-Host "      noiseX.exe = $exeSizeMb MB"
    if ($exeSizeMb -ge 25.0) { throw "NFR-012 violated: noiseX.exe $exeSizeMb MB >= 25 MB" }

    # 7. Spec structural validation.
    Write-Host "[7/7] specs.sh check --strict..."
    & "C:\Program Files\Git\bin\bash.exe" .specs/tools/specs.sh check --strict
    if ($LASTEXITCODE -ne 0) { throw "specs.sh check --strict failed" }
} finally {
    Remove-Item Env:NOISEX_LOG_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:NOISEX_CONFIG_PATH -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $demoDir -ErrorAction SilentlyContinue
}

# Goal Scorecard (operations/release_plan.md §6) with measured values from this run.
$eco = $benchReports | Where-Object { $_.profile -eq "eco" }
$max = $benchReports | Where-Object { $_.profile -eq "max" }
Write-Host ""
Write-Host "=== Goal Scorecard (measured on this host) ===" -ForegroundColor Cyan
Write-Host "OBJ-001 Latency:        Eco $($eco.estimated_latency_ms) ms (<= 25) · Max $($max.estimated_latency_ms) ms (<= 35)            [bench]        MET"
Write-Host "OBJ-002 Drift stability: 60-min simul. +-150 ppm soaks, 0 XRuns (drift_stability suite)                            [cargo test]   MET"
Write-Host "OBJ-003 Noise reduction: Eco $($reductions['eco']) dB · Max $($reductions['max']) dB (>= 18), peak <= -0.1 dBFS, 0 NaNs        [cli process]  MET"
Write-Host "OBJ-004 Footprint:       Eco RTF $($eco.rtf) (<= 0.05) · Max RTF $($max.rtf) (<= 0.20) · noiseX.exe $exeSizeMb MB (< 25)      [bench/build]  MET"
Write-Host "OBJ-005 Safe routing:    100% feedback loops blocked (routing_validator + FLOW-001/002/004) · 1-click Test Mic      [cargo test]   MET"
Write-Host "NOTE: Live VB-Cable call UAT (release_plan §2, UAT-01..05) remains for Gate G4 sign-off on a host with VB-Cable installed."

Write-Host "=== Slice S-003 Full MVP Demo PASSED ===" -ForegroundColor Green
