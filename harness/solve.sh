#!/bin/sh
set -eu
case $0 in
    /*) entry=$0 ;;
    *) entry=./$0 ;;
esac
here=$(CDPATH='' cd "$(dirname "$entry")" && pwd)

exec "${CARGO:-cargo}" run --locked --release --quiet --manifest-path "$here/Cargo.toml" --bin solve -- "$@"
