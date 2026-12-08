# Copyright (c) 2026 Kevin J. Rice
"""Check the installed pyrmathcheb wheel: pyo3 module in use, ctypes fallback, file list, workflow, docs.

Scenarios of python/tests/features/pyo3_wheel.feature. The gate step "Python: maturin wheel build,
install and replay through the pyo3 module" runs this file with the Python of the wheel venv:

    PYRMATHCHEB_WHEEL=target/wheels/pyrmathcheb-0.1.0-cp311-abi3-<platform>.whl PYRMATHCHEB_ROOT=. \
    target/wheel-venv/bin/python python/tests/test_pyo3_wheel.py
"""

from __future__ import annotations

import inspect
import os
import re
import subprocess
import sys
import timeit
import zipfile
from pathlib import Path

import pyrmathcheb
from pyrmathcheb import _errors, _native_pyo3
from pyrmathcheb._functions import FUNCTIONS

ROOT = Path(os.environ.get("PYRMATHCHEB_ROOT", Path(__file__).resolve().parents[2])).resolve()
SITE = "/site-packages/pyrmathcheb/"

# The fallback check runs in a child interpreter: it blocks the pyo3 module, then imports the package.
FALLBACK = """
import sys
sys.modules["pyrmathcheb._native_pyo3"] = None
import pyrmathcheb
from pyrmathcheb import _errors
from pyrmathcheb._functions import FUNCTIONS
assert pyrmathcheb._BACKEND_NAME == "pyrmathcheb._native", pyrmathcheb._BACKEND_NAME
assert pyrmathcheb.ChebError is _errors.ChebError
assert all(getattr(pyrmathcheb, name) is FUNCTIONS[name] for name in FUNCTIONS)
print(" ".join(pyrmathcheb.__all__))
"""


def public_names() -> list[str]:
    """The `__all__` of the package with the pyo3 module."""
    return list(pyrmathcheb.__all__)


def shape(signature: inspect.Signature) -> list[tuple[str, object, object]]:
    """The parameter names, kinds and defaults. A compiled function has no annotations."""
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def test_installed_wheel_uses_pyo3() -> None:
    """Scenario 'installed wheel uses the pyo3 module'."""

    assert SITE in Path(pyrmathcheb.__file__).as_posix(), pyrmathcheb.__file__
    assert SITE in Path(_native_pyo3.__file__).as_posix(), _native_pyo3.__file__
    assert pyrmathcheb._BACKEND_NAME == "pyrmathcheb._native_pyo3", pyrmathcheb._BACKEND_NAME
    assert pyrmathcheb.series_add is _native_pyo3.series_add
    assert pyrmathcheb.ChebError is _native_pyo3.ChebError


def test_fallback_to_ctypes() -> None:
    """Scenario 'fallback to the ctypes layer': same public names, ctypes calls."""
    result = subprocess.run(
        [sys.executable, "-c", FALLBACK],
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
    )
    assert result.stdout.split() == public_names()


def test_same_signatures_and_errors() -> None:
    """Each public function has the same signature in both layers, and errors have the same classes."""

    for name, theirs in FUNCTIONS.items():
        ours = getattr(pyrmathcheb, name)
        assert shape(inspect.signature(ours)) == shape(inspect.signature(theirs)), name
    for name in pyrmathcheb.__all__:
        if name.endswith("Error") and name != "LibraryNotFoundError":
            ours, theirs = getattr(pyrmathcheb, name), getattr(_errors, name)
            assert ours.__name__ == theirs.__name__, name
            bases = [base.__name__ for base in ours.__mro__]
            assert bases == [base.__name__ for base in theirs.__mro__], name
    for module, errors in ((pyrmathcheb, pyrmathcheb), (FUNCTIONS, _errors)):
        call = module["series_add"] if isinstance(module, dict) else module.series_add
        try:
            call([], [1.0], [0.0])
        except errors.EmptySliceError as error:
            text = (type(error).__name__, str(error), error.status, error.name)
        else:
            message = "series_add accepted an empty slice"
            raise AssertionError(message)
        if module is pyrmathcheb:
            first = text
    assert first == text, (first, text)


def test_wheel_holds_both_layers() -> None:
    """Scenario 'wheel holds both layers'."""
    wheel = os.environ.get("PYRMATHCHEB_WHEEL")
    assert wheel, "PYRMATHCHEB_WHEEL must name the built wheel"
    names = zipfile.ZipFile(wheel).namelist()
    assert any(re.fullmatch(r"pyrmathcheb/_native_pyo3\.(abi3\.so|pyd|so)", n) for n in names), names
    for part in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        assert f"pyrmathcheb/{part}" in names, part
    assert any(n.startswith("pyrmathcheb/_lib/") for n in names), names


def test_workflow_uses_maturin() -> None:
    """Scenario 'workflow builds with maturin and publishes only by trusted publishing'."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    assert "PyO3/maturin-action@" in text
    assert "cibuildwheel" not in text
    for os_name, arch in (
        ("ubuntu-24.04", "x86_64"),
        ("ubuntu-24.04-arm", "aarch64"),
        ("macos-15-intel", "x86_64"),
        ("macos-15", "arm64"),
        ("windows-2022", "AMD64"),
    ):
        assert f"{{ os: {os_name}, arch: {arch}" in text, (os_name, arch)
    lowered = text.lower()
    for word in ("secrets.", "upload --", "twine", "pypi_token", "maturin publish"):
        assert word not in lowered, word
    # The publish job is the only publisher: PyPI trusted publishing, no token.
    assert "  publish:\n" in text
    assert "pypa/gh-action-pypi-publish@" in text
    assert "command: build" in text


def test_docs_describe_compiled_module() -> None:
    """Scenario 'docs describe the compiled module'."""
    text = (ROOT / "docs/python.md").read_text()
    assert "pyrmathcheb._native_pyo3" in text
    assert "call overhead" in text.lower()


def test_call_overhead() -> None:
    """Print the time of one eval_series call through each layer (the numbers of docs/python.md)."""
    for size, number in ((4, 20000), (1000, 2000)):
        coeffs = [0.001 * i for i in range(size)]
        for name, function in (("pyo3", _native_pyo3.eval_series), ("ctypes", FUNCTIONS["eval_series"])):
            calls = timeit.repeat(lambda f=function, c=coeffs: f(c, 0.3), number=number, repeat=3)
            print(f"overhead: {name} eval_series {size} coefficients: {min(calls) / number * 1e6:.2f} us")


def main() -> int:
    """Run every test of this file without pytest; return 0 when all pass."""
    failed = 0
    for name, test in sorted(globals().items()):
        if name.startswith("test_") and callable(test):
            try:
                test()
            except AssertionError as error:
                failed += 1
                print(f"FAIL {name}: {error}")
            else:
                print(f"ok {name}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
