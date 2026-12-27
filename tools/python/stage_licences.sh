#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$root/$licence" ]]; then
    echo "missing licence file: $root/$licence" >&2
    exit 1
  fi
done
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/python/"
