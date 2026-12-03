param(
    [int]$Runs = 1,
    [string]$Tag = "z1",
    [string]$MaxTokens = "16384"
)

$ErrorActionPreference = "Stop"

if (-not $env:MIMO_API_KEY -and -not $env:MIMO_API_KEY_FILE) {
    Write-Error "MIMO_API_KEY (or MIMO_API_KEY_FILE) is not set."
    exit 2
}
if (-not $env:MIMO_BASE_URL) {
    $env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
}
if (-not $env:MIMO_PROXY) {
    $env:MIMO_PROXY = "http://127.0.0.1:7897"
}
$env:MIMO_MAX_TOKENS = $MaxTokens
if (-not $env:MIMO_HTTP_TIMEOUT_SECS) { $env:MIMO_HTTP_TIMEOUT_SECS = "180" }
if (-not $env:RBENCH_TEST_TIMEOUT_SECS) { $env:RBENCH_TEST_TIMEOUT_SECS = "60" }

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root

$tasks = @(
    "03-254-box-take",
    "03-255-peek-next-if-map",
    "03-256-element-offset",
    "03-257-subslice-range",
    "03-258-lazy-get",
    "03-259-peek-next-if-map-mut",
    "03-260-deque-retain-back",
    "03-261-box-map",
    "03-262-rc-map",
    "03-263-str-substr-range"
)

$bin = Join-Path $root "target\release\baseline.exe"
if (-not (Test-Path $bin)) {
    cargo build --release --bin baseline | Out-Null
}

$rows = @()
foreach ($name in $tasks) {
    $dir = Join-Path $root "..\..\gotcha\candidates\$name"
    Write-Host "=== $name ===" -ForegroundColor Cyan
    & $bin $dir --runs $Runs --tag $Tag | Out-Host
    $resultFile = Join-Path $dir "ai\result-$Tag.txt"
    $verdicts = @()
    if (Test-Path $resultFile) {
        $verdicts = Get-Content $resultFile |
            Select-String '^run \d+:' |
            ForEach-Object { ($_.Line -split ': ', 2)[1].Trim() }
    }
    $flips = @($verdicts | Where-Object { $_ -match '^(COMPILE_ERROR|TEST_FAIL|TIMEOUT)$' }).Count
    $rows += [pscustomobject]@{
        Task   = $name
        Runs   = ($verdicts -join ",")
        Flips  = $flips
        Valid  = ($flips -ge 2)
    }
}

$rows | Format-Table -AutoSize
Pop-Location
