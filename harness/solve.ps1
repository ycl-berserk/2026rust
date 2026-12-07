$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
$cargo = if ($env:CARGO) { $env:CARGO } else { 'cargo' }
& $cargo run --locked --release --quiet --manifest-path $manifest --bin solve -- @args
exit $LASTEXITCODE
