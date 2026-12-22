$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $repoRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
}

Write-Host "=== noiseX Slice S-001 Hybrid DSP & Offline WAV Demo ===" -ForegroundColor Cyan

$demoDir = Join-Path ([System.IO.Path]::GetTempPath()) ("noisex_demo_s001_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $demoDir | Out-Null
try {
    $env:NOISEX_LOG_DIR = Join-Path $demoDir "logs"
    $fixture47 = Join-Path $repoRoot "tests\fixtures\noisy_speech_48k_mono.wav"
    if (-not (Test-Path $fixture47)) { throw "Missing committed fixture: $fixture47" }

    # 1. Denoise the committed noisy-speech fixture in Eco and Max at 100% strength (task contract)
    Write-Host "[1/4] Processing noisy fixture with Eco and Max profiles..."
    foreach ($profile in @("eco", "max")) {
        $outWav = Join-Path $demoDir "clean_${profile}.wav"
        $jsonOut = cargo run --release -q -p noisex-cli -- process --input $fixture47 --output $outWav --profile $profile --strength 1.0 --gate-dbfs -45.0 --json
        if ($LASTEXITCODE -ne 0) { throw "noisex-cli process failed for profile $profile" }
        $rep = $jsonOut | ConvertFrom-Json
        Write-Host "      [$profile] frames=$($rep.frames_processed) noise_reduction=$($rep.noise_floor_reduction_db) dB peak=$($rep.peak_dbfs) dBFS rtf=$($rep.rtf)"
        if ($rep.frames_processed -le 0) { throw "Expected >0 frames processed for $profile" }
        if ($rep.noise_floor_reduction_db -lt 18.0) { throw "NFR-003 violated for $profile`: reduction $($rep.noise_floor_reduction_db) dB < 18.0 dB" }
        if ($rep.peak_dbfs -gt -0.099) { throw "Peak ceiling violated for $profile`: $($rep.peak_dbfs) dBFS" }
        if (-not (Test-Path $outWav)) { throw "Clean WAV not written for $profile" }
    }

    # 2. Release RTF + CR-005 latency budget gate (NFR-001 / NFR-004)
    Write-Host "[2/4] Running release RTF & latency budget gate (bench --profile both --assert-budgets)..."
    $benchJson = cargo run --release -q -p noisex-cli -- bench --profile both --channels 1 --duration-secs 10 --assert-budgets --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli bench --assert-budgets failed" }
    $reports = $benchJson | ConvertFrom-Json
    foreach ($rep in $reports) {
        Write-Host "      [$($rep.profile)] rtf=$($rep.rtf) (<= $($rep.target_rtf)) latency=$($rep.estimated_latency_ms) ms (<= $($rep.target_latency_ms) ms) zero_nans=$($rep.zero_nans) passed=$($rep.passed)"
        if (-not $rep.passed) { throw "Budget assertion failed for profile $($rep.profile)" }
    }

    # 3. DSP real-time safety + quality suites (DR-005 zero-alloc, NFR-003 SNR, DR-007 guards)
    Write-Host "[3/4] Running noisex-dsp realtime_no_alloc + snr_quality suites..."
    cargo test --release -p noisex-dsp --test realtime_no_alloc --test snr_quality
    if ($LASTEXITCODE -ne 0) { throw "noisex-dsp realtime/SNR suites failed" }

    # 4. FLOW-005 CLI contract E2E suite
    Write-Host "[4/4] Running FLOW-005 CLI contract E2E suite..."
    cargo test --release -p noisex-cli --tests
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli E2E suites failed" }
} finally {
    Remove-Item Env:NOISEX_LOG_DIR -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $demoDir -ErrorAction SilentlyContinue
}

Write-Host "=== Slice S-001 DSP & Offline WAV Demo PASSED ===" -ForegroundColor Green
