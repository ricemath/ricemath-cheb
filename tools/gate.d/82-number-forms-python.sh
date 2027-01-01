step "Python: number forms, register coverage and checked inputs"
python3 -I tools/gen_python_number_forms.py --check
RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" \
  PYTHONPATH="$PWD/python" timeout 60 python3 python/tests/test_number_forms.py
ruff check --config tools/lint/ruff.toml tools/gen_python_number_forms.py python/pyrmathcheb/_number_dispatch.py python/tests/test_number_forms.py
