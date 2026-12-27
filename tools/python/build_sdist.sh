#!/usr/bin/env bash
# Build the pyrmathcheb source package into OUT_FOLDER.
# maturin takes the licence files from the root crate and refuses copies in python/,
# so the copies are moved out for the build and put back at EXIT, also after a failure.
# Usage: tools/python/build_sdist.sh OUT_FOLDER   (MATURIN=path overrides the maturin command)
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
licences="LICENSE-MIT LICENSE-APACHE NOTICE"
stash="$(mktemp -d)"
restore() {
  for f in $licences; do
    if [ -e "$stash/$f" ]; then mv -f "$stash/$f" "$root/python/$f"; fi
  done
  rm -rf "$stash"
}
trap restore EXIT
for f in $licences; do
  if [ -e "$root/python/$f" ]; then mv "$root/python/$f" "$stash/$f"; fi
done
(cd "$root/python" && ${MATURIN:-maturin} sdist --out "$out")
