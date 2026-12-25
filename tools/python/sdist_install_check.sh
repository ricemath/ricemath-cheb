#!/usr/bin/env bash
# Install the pyrmathcheb source package in a new virtual environment and replay the fixtures.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# No built C library may be in the package: the ctypes layer must load the pyo3 module file.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
folder="$1"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
# Optional: RICEMATH_CHEB_UNCERTAINTY_RESULTS names the second results file.
if [ -n "${RICEMATH_CHEB_UNCERTAINTY_RESULTS:-}" ]; then
  RICEMATH_CHEB_UNCERTAINTY_RESULTS="$(cd "$(dirname "$RICEMATH_CHEB_UNCERTAINTY_RESULTS")" && pwd)/$(basename "$RICEMATH_CHEB_UNCERTAINTY_RESULTS")"
  export RICEMATH_CHEB_UNCERTAINTY_RESULTS
fi
archive=$(find "$folder" -maxdepth 1 -name '*.tar.gz' | sort)
[ "$(printf '%s\n' "$archive" | grep -c .)" = 1 ] || { echo "expected exactly one .tar.gz in $folder" >&2; exit 1; }
archive="$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
unset RICEMATH_CHEB_LIB PYTHONPATH
python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[ -x "$py" ] || py="$tmp/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$tmp/src" "$tmp/wheels"
  tar -xzf "$archive" -C "$tmp/src"
  top=$(find "$tmp/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
  (cd "$top" && maturin build --release --offline --out "$tmp/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$tmp/wheels" pyrmathcheb
fi
site=$("$py" -c 'import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec("pyrmathcheb").origin).parent)')
[ ! -e "$site/_lib" ] || { echo "the install holds _lib/: the source package must not carry a C library" >&2; exit 1; }
mkdir "$tmp/run"
(
  cd "$tmp/run"
  "$py" -c '
import ctypes
from pathlib import Path
import pyrmathcheb
from pyrmathcheb import _native
module = _native.module_file()
assert module is not None and module.is_file(), module
assert not (Path(_native.__file__).parent / "_lib").exists()
assert isinstance(_native.LIB, ctypes.CDLL)
assert _native.LIB._name == str(module), (_native.LIB._name, module)
print("ctypes layer loaded", module)
'
  RICEMATH_CHEB_RESULTS="$results" PYRMATHCHEB_REQUIRE_PYO3=1 "$py" "$root/python/tests/test_replay.py"
)
