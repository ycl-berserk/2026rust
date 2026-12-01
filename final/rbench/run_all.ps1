param(
    [int]$Runs = 3,
    [string]$Task = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root

if (-not $env:MIMO_API_KEY) {
    Write-Error "请先设置 `$env:MIMO_API_KEY（不要写进仓库）"
}

$tasksRoot = Join-Path $root "..\..\gotcha\tasks"
$tasks = if ($Task) {
    @(Get-Item (Join-Path $tasksRoot $Task))
} else {
    Get-ChildItem $tasksRoot -Directory | Sort-Object Name
}

$rows = @()
foreach ($t in $tasks) {
    Write-Host "`n=== $($t.Name) ===" -ForegroundColor Cyan
    $output = & cargo run --release --quiet --bin baseline -- $t.FullName --runs $Runs 2>&1
    $output | ForEach-Object { Write-Host $_ }
    $result = Join-Path $t.FullName "ai\result.txt"
    $verdicts = if (Test-Path $result) {
        (Get-Content $result | Select-String "^run \d+:" | ForEach-Object { $_.Line })
    } else { @() }
    $rows += [pscustomobject]@{ Task = $t.Name; Runs = ($verdicts -join " | ") }
}

Write-Host "`n===== 汇总 =====" -ForegroundColor Green
$rows | Format-Table -AutoSize

Pop-Location
