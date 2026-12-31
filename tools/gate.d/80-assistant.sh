#!/bin/sh
# The Python gate has built the C library and installed the wheel before this step.
set -eu
export RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so"
export PYTHONPATH="$PWD/python"
timeout 60 python3 tools/check_assistant.py pyrmathcheb --self-test
timeout 60 python3 tools/check_assistant.py pyrmathcheb
timeout 60 python3 tools/test_check_assistant.py
timeout 60 python3 python/tests/test_assistant.py
# Open the resource from the installed wheel with no source package on the import path.
(
    unset PYTHONPATH RICEMATH_CHEB_LIB
    timeout 60 target/wheel-venv/bin/python python/tests/test_assistant.py
    timeout 60 target/wheel-venv/bin/python tools/check_assistant.py pyrmathcheb
)
ruff check --config tools/lint/ruff.toml tools/check_assistant.py tools/test_check_assistant.py python/tests/test_assistant.py
