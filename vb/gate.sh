#!/usr/bin/env bash
# Gate of the Visual Basic package: build with warnings as errors, replay tests, and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "Visual Basic gate: $*" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-cheb-capi
LIB="$PWD/target/release/libricemath_cheb_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"

# The replay data is in tests/fixtures (committed); the C# step reads the same files. No command writes it.
OUT=target/vb
NOSRC="$PWD/$OUT/nosrc"
rm -rf "$NOSRC" "$OUT/page"
mkdir -p "$NOSRC" "$OUT/page"

if git ls-files vb | grep -E '(^|/)(obj|bin)/' >/dev/null; then fail "vb/ has a tracked file of an obj/ or bin/ folder"; fi

# The example of the page: write it to a copy of the example project, so that the page is what runs.
python3 -I - "$OUT/page" <<'PY'
import re
import sys
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
quick = page.split("## Quick start", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", quick, re.DOTALL).group(1)
want = re.search(r"```text\n(.*?)```", quick, re.DOTALL).group(1)
Path(sys.argv[1], "Program.vb").write_text(code, encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want, encoding="utf-8")
PY
# The committed example must have the code of the page.
diff "$OUT/page/Program.vb" vb/example/Program.vb || fail "vb/example/Program.vb differs from the example on the page"

for proj in vb/example/Example.vbproj vb/tests/RiceMath.Cheb.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$NOSRC"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

export RICEMATH_CHEB_LIB="$LIB"
dotnet "$OUT/RiceMath.Cheb.Vb.Tests/bin/Release/net10.0/RiceMath.Cheb.Vb.Tests.dll"
dotnet "$OUT/Example/bin/Release/net10.0/Example.dll" > "$OUT/page/actual.txt"
diff "$OUT/page/expected.txt" "$OUT/page/actual.txt" || fail "the output of the example differs from the page"
echo "Visual Basic: all tests and the example passed"
