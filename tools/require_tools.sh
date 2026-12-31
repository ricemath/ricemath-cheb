# Sourced by tools/gate.sh before its first step. require_tools NAME...: names every program that is
# not on PATH, one "MISSING TOOL: name" line each, and returns 1 when one or more are missing.
require_tools() {
  local missing=0 name
  for name in "$@"; do
    if ! command -v "$name" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$name" >&2
      missing=1
    fi
  done
  return "$missing"
}
