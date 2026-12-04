param(
    [string]$Tag = "s1"
)

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$candidatesRoot = Join-Path $root "..\..\gotcha\candidates"

$rows = @()
foreach ($t in Get-ChildItem $candidatesRoot -Directory | Sort-Object Name) {
    $file = Join-Path $t.FullName "ai\result-$Tag.txt"
    if (-not (Test-Path $file)) { continue }
    $verdicts = Get-Content $file |
        Select-String '^run \d+:' |
        ForEach-Object { ($_.Line -split ': ', 2)[1].Trim() }
    $flips = @($verdicts | Where-Object {
        $_ -match '^(COMPILE_ERROR|TEST_FAIL|TIMEOUT)$'
    }).Count
    $rows += [pscustomobject]@{
        Task  = $t.Name
        Runs  = ($verdicts -join ",")
        Flips = $flips
    }
}

$rows | Format-Table -AutoSize
