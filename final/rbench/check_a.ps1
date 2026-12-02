param(
    [switch]$SkipBaseline
)

# A 部分自检：
#   1) 每道题的正解必须 PASS；
#   2) 设置了 MIMO_API_KEY 且没加 -SkipBaseline 时，跑基线 3 次，
#      要求 3 次里至少 2 次不是 PASS（COMPILE_ERROR / TEST_FAIL / TIMEOUT）。
#
# 用法：
#   $env:MIMO_API_KEY = "..."
#   powershell -ExecutionPolicy Bypass -File .\check_a.ps1
#   powershell -ExecutionPolicy Bypass -File .\check_a.ps1 -SkipBaseline

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root

$tasksRoot = Join-Path $root "..\..\gotcha\tasks"
$tasks = Get-ChildItem $tasksRoot -Directory | Sort-Object Name
$rows = @()
$failed = 0

foreach ($t in $tasks) {
    Write-Host "`n=== $($t.Name) ===" -ForegroundColor Cyan

    $lib = Join-Path $t.FullName "src\lib.rs"
    $judgeOut = & cargo run --release --quiet --bin judge -- $t.FullName $lib 2>&1
    $judgeVerdict = (($judgeOut | Select-String "^VERDICT:" | Select-Object -First 1).Line -replace "VERDICT: ", "").Trim()
    $solutionOk = $judgeVerdict -eq "PASS"
    if (-not $solutionOk) { $failed++ }
    Write-Host "正解：$judgeVerdict"

    $baselineOk = $null
    $runsText = ""
    if (-not $SkipBaseline -and $env:MIMO_API_KEY) {
        & cargo run --release --quiet --bin baseline -- $t.FullName --runs 3 2>&1 | ForEach-Object { Write-Host $_ }
        $resultFile = Join-Path $t.FullName "ai\result.txt"
        if (Test-Path $resultFile) {
            $runLines = Get-Content $resultFile | Select-String "^run \d+:" | ForEach-Object { $_.Line }
            $runsText = ($runLines -join "; ")
            $flipped = ($runLines | Where-Object { $_ -match "COMPILE_ERROR|TEST_FAIL|TIMEOUT" }).Count
            $apiErrors = ($runLines | Where-Object { $_ -match "API_ERROR|JUDGE_ERROR" }).Count
            $baselineOk = ($flipped -ge 2) -and ($apiErrors -eq 0)
            if (-not $baselineOk) { $failed++ }
            Write-Host "基线：$runsText（翻车 $flipped/3）"
        } else {
            $baselineOk = $false
            $failed++
            Write-Host "基线：没有生成 ai/result.txt" -ForegroundColor Red
        }
    } else {
        $runsText = "未跑"
    }

    $rows += [pscustomobject]@{
        Task      = $t.Name
        Solution  = $judgeVerdict
        Runs3     = $runsText
        Valid     = if ($null -eq $baselineOk) { "待测" } elseif ($solutionOk -and $baselineOk) { "是" } else { "否" }
    }
}

Write-Host "`n===== A 部分自检汇总 =====" -ForegroundColor Green
$rows | Format-Table -AutoSize

$report = @()
$report += "# A 部分自检结果"
$report += ""
$report += "生成时间：$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
$report += ""
$report += "| Task | Solution | Runs3 | Valid |"
$report += "| --- | --- | --- | --- |"
foreach ($r in $rows) {
    $report += "| $($r.Task) | $($r.Solution) | $($r.Runs3) | $($r.Valid) |"
}
$report += ""
if ($failed -gt 0) {
    $report += "有 $failed 项未达标，见上表。"
} else {
    $report += "全部达标。"
}
$reportPath = Join-Path $root "..\..\gotcha\VALIDATION.md"
$report | Set-Content -Encoding utf8 $reportPath
Write-Host "`n已写入 $reportPath"

Pop-Location
if ($failed -gt 0) { exit 1 }


