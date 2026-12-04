param(
    [string]$Tag = "final1"
)

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$tasksRoot = Join-Path $root "..\..\gotcha\tasks"

$rows = @()
foreach ($t in Get-ChildItem $tasksRoot -Directory | Sort-Object Name) {
    $file = Join-Path $t.FullName "ai\result-$Tag.txt"
    $verdicts = @()
    if (Test-Path $file) {
        $verdicts = Get-Content $file |
            Select-String '^run \d+:' |
            ForEach-Object { ($_.Line -split ': ', 2)[1].Trim() }
    }
    $flips = @($verdicts | Where-Object {
        $_ -match '^(COMPILE_ERROR|TEST_FAIL|TIMEOUT)$'
    }).Count
    $apiErrors = @($verdicts | Where-Object {
        $_ -match '^(API_ERROR|JUDGE_ERROR)$'
    }).Count
    $rows += [pscustomobject]@{
        Task  = $t.Name
        Runs  = ($verdicts -join ",")
        Flips = $flips
        Api   = $apiErrors
        Valid = ($flips -ge 2 -and $apiErrors -eq 0)
    }
}

$rows | Format-Table -AutoSize

$validCount = @($rows | Where-Object { $_.Valid }).Count
Write-Output "valid=$validCount/$($rows.Count) (tag=$Tag)"
