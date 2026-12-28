#!/usr/bin/env bash
# The gate of the PHP package: generated files are current, every file parses, the tests and the page example run.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'the PHP extension ffi is not loaded: extension_loaded("ffi") is false'

echo "== PHP: generated files are current"
python3 -I tools/gen_php.py --check
if command -v ruff >/dev/null 2>&1; then
  ruff check --no-cache --config tools/lint/ruff.toml tools/gen_php.py
fi
php -r 'json_decode(file_get_contents("php/composer.json"), false, 512, JSON_THROW_ON_ERROR);' || fail "php/composer.json is not valid JSON"

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-cheb-capi
LIB="$PWD/target/release/libricemath_cheb_capi.so"
[ -f "$LIB" ] || fail "the build did not make $LIB"
mkdir -p target/php

echo "== PHP: syntax of each file"
while IFS= read -r f; do
  php -l "$f" >/dev/null || fail "syntax error in $f"
done < <(find php -name '*.php' | sort)

echo "== PHP: tests (with the replay data of tests/fixtures, the same data as the Java replay)"
for t in coverage replay errors smoke loader page; do
  RICEMATH_CHEB_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=1 "php/tests/${t}_test.php"
done
echo "PHP gate: ok"
