$entry = Join-Path $PSScriptRoot 'src/solve.py'
if ($env:PYTHON) {
    & $env:PYTHON $entry @args
    exit $LASTEXITCODE
}
foreach ($python in @('python', 'py', 'python3')) {
    $command = Get-Command $python -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $command -or $command.Source -like '*\Microsoft\WindowsApps\*') { continue }
    $selector = if ($python -eq 'py') { @('-3') } else { @() }
    & $command.Source @selector -c 'import sys; raise SystemExit(sys.version_info < (3, 10))' 2>$null
    if ($LASTEXITCODE -eq 0) {
        & $command.Source @selector $entry @args
        exit $LASTEXITCODE
    }
}
[Console]::Error.WriteLine('Harness requires Python 3.10 or newer. Set PYTHON to its executable.')
exit 2
