#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-cheb-capi
LIB="$PWD/target/release/libricemath_cheb_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"

# The replay data is in tests/fixtures (committed); the Java step reads the same files.
OUT=target/kotlin
rm -rf "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/cheb/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" kotlin/src/main/kotlin/com/ricemath/cheb/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin/*.kt

CP="$OUT/java:$OUT/classes:$OUT/test:$STDLIB"
for t in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.cheb.lib="$LIB" -Dcheb.repo="$PWD" -cp "$CP" TestMainKt "$t"
done

# The example of the page: compile it, run it, compare its output with the page.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
quick = page.split("## Quick start", 1)[1]
code = re.search(r"```kotlin\n(.*?)```", quick, re.DOTALL).group(1)
want = re.search(r"```text\n(.*?)```", quick, re.DOTALL).group(1)
Path(sys.argv[1], "Example.kt").write_text(code, encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want, encoding="utf-8")
PY
mkdir -p "$OUT/example/classes"
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.cheb.lib="$LIB" -cp "$OUT/java:$OUT/classes:$OUT/example/classes:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the output of the example differs from the page"
echo "Kotlin: all tests and the example passed"
