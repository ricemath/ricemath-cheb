#!/usr/bin/env bash
# Build and test the Fortran package from a copy, so that the source tree stays clean.
# Run from the repository root: bash fortran/tools/check.sh
set -euo pipefail
root=$PWD
lib="$root/target/release"
mkdir -p "$root/target/fortran"
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results > "$root/target/fortran/results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results -- --matlab-samples > "$root/target/fortran/samples.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases > "$root/target/fortran/uncertainty.tsv"
python3 -I fortran/tools/check_coverage.py "$root"
work=$(mktemp -d)
cp -r fortran/fpm.toml fortran/src fortran/test fortran/example "$work/"
cd "$work"
flags=(--flag "-O1 -Wall -Werror -std=f2018 -fimplicit-none" --link-flag "-L$lib -Wl,-rpath,$lib")
RICEMATH_CHEB_REMEZ="$root/tests/data/remez.tsv" RICEMATH_CHEB_RESULTS="$root/target/fortran/results.tsv" RICEMATH_CHEB_UNCERTAINTY="$root/target/fortran/uncertainty.tsv" RICEMATH_CHEB_SAMPLES="$root/target/fortran/samples.tsv" \
  fpm test "${flags[@]}" | tee "$root/target/fortran/test.out"
grep -q '^replay: [1-9][0-9]* cases, 0 differences$' "$root/target/fortran/test.out"
grep -q '^errors: ok$' "$root/target/fortran/test.out"
grep -q '^minimax: ok$' "$root/target/fortran/test.out"
fpm run --example example "${flags[@]}" > "$root/target/fortran/example.actual"
awk '
  /^<!-- expected output of fortran\/example\/example.f90 -->$/ { marker = 1; next }
  marker && /^```text$/ { block = 1; next }
  block && /^```$/ { exit }
  block { print }
' "$root/fortran/README.md" > "$root/target/fortran/example.expected"
test -s "$root/target/fortran/example.expected"
# fpm writes its own progress lines first: compare the last lines only.
tail -n "$(wc -l < "$root/target/fortran/example.expected")" "$root/target/fortran/example.actual" \
  | diff -u "$root/target/fortran/example.expected" -
cd "$root"
rm -rf "$work"
