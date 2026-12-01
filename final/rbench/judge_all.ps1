param(
    [string]$Task = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root

$tasksRoot = Join-Path $root "..\..\gotcha\tasks"
$tasks = if ($Task) {
    @(Get-Item (Join-Path $tasksRoot $Task))
} else {
    Get-ChildItem $tasksRoot -Directory | Sort-Object Name
}

foreach ($t in $tasks) {
    $lib = Join-Path $t.FullName "src\lib.rs"
    $out = & cargo run --release --quiet --bin judge -- $t.FullName $lib 2>&1
    $verdict = ($out | Select-String "^VERDICT:" | Select-Object -First 1).Line
    "{0}  {1}" -f $t.Name, $verdict
}

Pop-Location
