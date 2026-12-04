#!/bin/sh
set -eu
case $0 in
    /*) entry=$0 ;;
    *) entry=./$0 ;;
esac
here=$(CDPATH='' cd "$(dirname "$entry")" && pwd)

if [ -n "${PYTHON:-}" ]; then
    exec "$PYTHON" "$here/src/solve.py" "$@"
fi
for python in python3 python; do
    if "$python" -c 'import sys; raise SystemExit(sys.version_info < (3, 10))' >/dev/null 2>&1; then
        exec "$python" "$here/src/solve.py" "$@"
    fi
done
echo 'Harness requires Python 3.10 or newer. Set PYTHON to its executable.' >&2
exit 2
