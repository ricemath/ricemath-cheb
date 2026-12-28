#!/usr/bin/env bash
# Build and test the Swift package, run the example of the page and compare its output.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check || fail "generated files differ: run python3 tools/gen_swift.py"
cargo build --release --offline --locked -p ricemath-cheb-capi
LIB="$PWD/target/release"
[ -f "$LIB/libricemath_cheb_capi.so" ] || fail "no $LIB/libricemath_cheb_capi.so"
if grep -rn "unsafeFlags" swift/Package.swift; then fail "Package.swift has unsafeFlags"; fi
# The replay data is the tests/fixtures folder, the same data that the Java replay reads.
[ -d tests/fixtures ] || fail "no tests/fixtures folder"
mkdir -p target/swift
SCRATCH="$PWD/target/swift"
LINK=(-Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")
export CHEB_REPO="$PWD"

LOG="$SCRATCH/test.log"
swift test --package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$LOG"
N=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$LOG" | tail -n 1)
[ -n "$N" ] && [ "$N" -gt 0 ] || fail "no executed XCTest test (no line 'Executed N tests')"
if grep -qi "skipped" "$LOG"; then fail "a test was skipped"; fi
if grep -q "warning:" "$LOG"; then fail "the build gave a warning"; fi
echo "Swift: $N tests executed"

swift build --package-path swift --scratch-path "$SCRATCH" --product RiceMathChebExample \
  -Xswiftc -warnings-as-errors "${LINK[@]}"
python3 -I - "$PWD" "$SCRATCH" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

root, scratch = Path(sys.argv[1]), Path(sys.argv[2])
page = (root / "swift/README.md").read_text(encoding="utf-8")
code = re.search(r"```swift\n(import Foundation\n.*?)```", page, re.DOTALL)
out = re.search(r"The program prints:\n\n```text\n(.*?)```", page, re.DOTALL)
if not code or not out:
    sys.exit("Swift gate: the page has no example or no output block")
source = (root / "swift/Sources/RiceMathChebExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("Swift gate: the example of the page differs from RiceMathChebExample/main.swift")
run = subprocess.run([scratch / "debug/RiceMathChebExample"], capture_output=True, text=True, check=False)
if run.stdout != out.group(1):
    sys.exit("Swift gate: the output of the example differs from the page:\n" + run.stdout)
print("Swift: the example runs and its output equals the page")
PY
echo "Swift gate: ok"
