step "batch calls: Python double buffers and errors"
RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" \
  PYTHONPATH="$PWD/python" timeout 60 python3 python/tests/test_batch.py
ruff check --config tools/lint/ruff.toml python/pyrmathcheb/_batch.py python/tests/test_batch.py
