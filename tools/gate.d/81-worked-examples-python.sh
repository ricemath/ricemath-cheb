step "Python: Worked examples page blocks"
cargo build --offline --locked $J --release -p ricemath-cheb-capi
printf 'Running python/tests/test_examples_page.py\n'
RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" \
  PYTHONPATH="$PWD/python" timeout 60 python3 python/tests/test_examples_page.py
ruff check --config tools/lint/ruff.toml python/tests/test_examples_page.py
