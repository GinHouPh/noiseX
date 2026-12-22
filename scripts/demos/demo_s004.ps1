$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $repoRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
}

Write-Host "=== noiseX Slice S-004/S-005 R2 Hotkeys & Login Auto-Launch Demo ===" -ForegroundColor Cyan

# 0. README gate (TASK-024 tests-first): R2 sections must exist before anything runs.
Write-Host "[0/5] Asserting README.md R2 sections..."
$readmePath = Join-Path $repoRoot "README.md"
if (-not (Test-Path $readmePath)) { throw "README.md missing at $readmePath" }
$readme = Get-Content $readmePath -Raw
foreach ($needle in @("Keyboard Shortcuts", "Start with Windows", "Ctrl+Alt+B", "Ctrl+Alt+M")) {
    if ($readme -notmatch [regex]::Escape($needle)) { throw "README.md missing required R2 content: $needle" }
}
Write-Host "      README.md documents Keyboard Shortcuts + Start with Windows."

$demoDir = Join-Path ([System.IO.Path]::GetTempPath()) ("noisex_demo_s004_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $demoDir | Out-Null
try {
    $env:NOISEX_LOG_DIR = Join-Path $demoDir "logs"
    $env:NOISEX_CONFIG_PATH = Join-Path $demoDir "config.toml"

    # 1. Lint / format gates (canonical commands, infrastructure.md).
    Write-Host "[1/5] cargo fmt --check && clippy -D warnings..."
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt check failed" }
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }

    # 2. Targeted R2 suites: FLOW-006 E2E, TX-mute/config, hotkey/registry glue.
    Write-Host "[2/5] Running FLOW-006 + tx_mute + hotkeys/autostart suites..."
    cargo test -p noisex-core --test e2e_flow006_hotkeys_and_login_launch --test tx_mute_and_hotkey_config
    if ($LASTEXITCODE -ne 0) { throw "FLOW-006 core suites failed" }
    cargo test -p noisex-app --test hotkeys_and_autostart
    if ($LASTEXITCODE -ne 0) { throw "hotkeys_and_autostart suite failed" }

    # 3. Full workspace regression (FLOW-001..FLOW-006 + every NFR suite).
    Write-Host "[3/5] cargo test --workspace..."
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test --workspace failed" }

    # 4. Release budget + binary-size gates (NFR-001/004/012 unchanged by R2).
    Write-Host "[4/5] Release bench --assert-budgets + noiseX.exe size (< 25 MB)..."
    $benchJson = cargo run --release -q -p noisex-cli -- bench --profile both --channels 1 --duration-secs 10 --assert-budgets --json
    if ($LASTEXITCODE -ne 0) { throw "noisex-cli bench --assert-budgets failed" }
    $reports = $benchJson | ConvertFrom-Json
    foreach ($rep in $reports) {
        Write-Host "      [$($rep.profile)] rtf=$($rep.rtf) latency=$($rep.estimated_latency_ms) ms passed=$($rep.passed)"
        if (-not $rep.passed) { throw "Budget assertion failed for profile $($rep.profile)" }
    }
    cargo build --release -p noisex-app -p noisex-cli
    if ($LASTEXITCODE -ne 0) { throw "release build failed" }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repoRoot "target" }
    $exePath = Join-Path $targetDir "release\noiseX.exe"
    if (-not (Test-Path $exePath)) { throw "noiseX.exe not found at $exePath" }
    $exeSizeMb = [math]::Round((Get-Item $exePath).Length / 1MB, 2)
    Write-Host "      noiseX.exe = $exeSizeMb MB"
    if ($exeSizeMb -ge 25.0) { throw "NFR-012 violated: noiseX.exe $exeSizeMb MB >= 25 MB" }

    # 5. Spec structural validation.
    Write-Host "[5/5] specs.sh check --strict..."
    & "C:\Program Files\Git\bin\bash.exe" .specs/tools/specs.sh check --strict
    if ($LASTEXITCODE -ne 0) { throw "specs.sh check --strict failed" }
} finally {
    Remove-Item Env:NOISEX_LOG_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:NOISEX_CONFIG_PATH -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $demoDir -ErrorAction SilentlyContinue
}

Write-Host "R2 summary: global hotkeys (Ctrl+Alt+B bypass / Ctrl+Alt+M TX mute, rebindable), tray Mute TX, opt-in --minimized login auto-launch; installer deferred per CR-004 (portable ZIP remains distribution)."
Write-Host "=== Slice S-004/S-005 R2 Demo PASSED ===" -ForegroundColor Green
