#!/usr/bin/env bash
# Build and test the COBOL binding (GnuCOBOL 3 or later) with the C library of capi/.
# Run from the repository root: bash cobol/tools/check.sh
set -euo pipefail
root=$PWD
lib="$root/target/release"
command -v cobc >/dev/null 2>&1 || { echo "required tool cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
version=$(cobc --version | head -n 1 | grep -Eo '[0-9]+\.[0-9]+(\.[0-9]+)?' | head -n 1)
[ "${version%%.*}" -ge 3 ] || { echo "required tool cobc must be GnuCOBOL 3 or later, found $version" >&2; exit 1; }
out="$root/target/cobol"
mkdir -p "$out/bin"
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results > "$out/results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases > "$out/uncertainty.tsv"
for program in test/replay test/errors example/example; do
  cobc -x -free -fstatic-call -Wall -I cobol/copy -o "$out/bin/$(basename "$program")" "cobol/$program.cob" \
    -L "$lib" -Q "-Wl,-rpath,$lib" -lricemath_cheb_capi
done
RICEMATH_CHEB_RESULTS="$out/results.tsv" "$out/bin/replay" | tee "$out/replay.out"
grep -Eq '^replay: [1-9][0-9]* cases, 0 differences' "$out/replay.out"
# The second file holds the fast transforms and amplitude_phase (the _u routines are not in COBOL).
RICEMATH_CHEB_RESULTS="$out/uncertainty.tsv" "$out/bin/replay" | tee "$out/replay_uncertainty.out"
grep -Eq '^replay: [1-9][0-9]* cases, 0 differences' "$out/replay_uncertainty.out"
"$out/bin/errors" | tee "$out/errors.out"
grep -q '^errors: ok$' "$out/errors.out"
"$out/bin/example" > "$out/example.actual"
awk '
  /^<!-- expected output of cobol\/example\/example.cob -->$/ { marker = 1; next }
  marker && /^```text$/ { block = 1; next }
  block && /^```$/ { exit }
  block { print }
' "$root/cobol/README.md" > "$out/example.expected"
test -s "$out/example.expected"
diff -u "$out/example.expected" "$out/example.actual"
echo "cobol: ok"
