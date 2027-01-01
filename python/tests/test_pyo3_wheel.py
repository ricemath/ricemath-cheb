# Copyright (c) 2026 Kevin J. Rice
"""Check the installed pyrmathcheb wheel: pyo3 module, ctypes fallback, file list, workflow, docs.

Scenarios of python/tests/features/pyo3_wheel.feature. The gate step "Python: maturin wheel build,
install and replay through the pyo3 module" runs this file with the Python of the wheel venv:

    PYRMATHCHEB_WHEEL=target/wheels/pyrmathcheb-0.1.2-cp311-abi3-<platform>.whl PYRMATHCHEB_ROOT=. \
    target/wheel-venv/bin/python python/tests/test_pyo3_wheel.py
"""

from __future__ import annotations

import importlib
import inspect
import os
import re
import struct
import sys
import timeit
import zipfile
from pathlib import Path

import pyrmathcheb
from pyrmathcheb import _errors, _native_pyo3
from pyrmathcheb._functions import FUNCTIONS

ROOT = Path(os.environ.get("PYRMATHCHEB_ROOT", Path(__file__).resolve().parents[2])).resolve()
SITE = "/site-packages/pyrmathcheb/"
PACKAGE = "pyrmathcheb"


def backend_name(package: object) -> str:
    """Return the name of the backend module that the package uses."""
    return vars(package)["_BACKEND_NAME"]


def public_names() -> list[str]:
    """Return the `__all__` of the package with the pyo3 module."""
    return list(pyrmathcheb.__all__)


def shape(signature: inspect.Signature) -> list[tuple[str, object, object]]:
    """Return the parameter names, kinds and defaults. A compiled function has no annotations."""
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def test_installed_wheel_uses_pyo3() -> None:
    """Scenario 'installed wheel uses the pyo3 module'."""
    assert SITE in Path(pyrmathcheb.__file__).as_posix(), pyrmathcheb.__file__
    assert SITE in Path(_native_pyo3.__file__).as_posix(), _native_pyo3.__file__
    assert backend_name(pyrmathcheb) == "pyrmathcheb._native_pyo3", backend_name(pyrmathcheb)
    assert struct.pack("d", pyrmathcheb.eval_series([1.1, 2.3], 0.123)) == struct.pack(
        "d", _native_pyo3.eval_series([1.1, 2.3], 0.123)
    )
    assert pyrmathcheb.ChebError is _native_pyo3.ChebError


def import_without_pyo3() -> list[str]:
    """Import the package again with the pyo3 module blocked; return its `__all__`.

    The modules of the package are taken out of `sys.modules` for the import and put back after it.
    """
    saved = {
        name: module
        for name, module in sys.modules.items()
        if name == PACKAGE or name.startswith(f"{PACKAGE}.")
    }
    for name in saved:
        del sys.modules[name]
    sys.modules[f"{PACKAGE}._native_pyo3"] = None
    try:
        package = importlib.import_module(PACKAGE)
        errors = importlib.import_module(f"{PACKAGE}._errors")
        functions = importlib.import_module(f"{PACKAGE}._functions").FUNCTIONS
        assert backend_name(package) == "pyrmathcheb._native", backend_name(package)
        assert package.ChebError is errors.ChebError
        assert all(inspect.unwrap(getattr(package, name)) is functions[name] for name in functions)
        return list(package.__all__)
    finally:
        for name in [n for n in sys.modules if n == PACKAGE or n.startswith(f"{PACKAGE}.")]:
            del sys.modules[name]
        sys.modules.update(saved)


def test_fallback_to_ctypes() -> None:
    """Scenario 'fallback to the ctypes layer': same public names, ctypes calls."""
    assert import_without_pyo3() == public_names()
    assert sys.modules[PACKAGE] is pyrmathcheb


def test_same_signatures_and_errors() -> None:
    """Check signatures of public functions and the classes of errors in both layers."""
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
    module_file = r"pyrmathcheb/_native_pyo3\.(abi3\.so|pyd|so)"
    assert any(re.fullmatch(module_file, n) for n in names), names
    for part in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        assert f"pyrmathcheb/{part}" in names, part
    assert any(n.startswith("pyrmathcheb/_lib/") for n in names), names


def test_workflow_uses_maturin() -> None:
    """Scenario 'workflow builds with maturin and publishes only by trusted publishing'."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    assert text.count("-m maturin build --release --locked --out ../wheelhouse") == 2
    assert "cibuildwheel" not in text
    for name, os_name in (
        ("linux-x86_64", "ubuntu-24.04"),
        ("linux-aarch64", "ubuntu-24.04-arm"),
        ("linux-i686", "ubuntu-24.04"),
        ("musllinux-x86_64", "ubuntu-24.04"),
        ("musllinux-aarch64", "ubuntu-24.04-arm"),
        ("macos-x86_64", "macos-15-intel"),
        ("macos-arm64", "macos-15"),
        ("windows-x64", "windows-2025"),
        ("windows-arm64", "windows-11-arm"),
    ):
        assert f"{{ name: {name}, os: {os_name}," in text, (name, os_name)
    lowered = text.lower()
    for word in ("secrets.", "upload --", "twine", "pypi_token", "maturin publish"):
        assert word not in lowered, word
    # The publish job is the only publisher: PyPI trusted publishing, no token.
    assert "  publish:\n" in text
    assert "pypa/gh-action-pypi-publish@" in text
    assert "RUSTUP_TOOLCHAIN: stable" in text


def test_docs_describe_compiled_module() -> None:
    """Scenario 'docs describe the compiled module'."""
    text = (ROOT / "docs/python.md").read_text()
    assert "pyrmathcheb._native_pyo3" in text
    assert "call overhead" in text.lower()


def test_call_overhead() -> None:
    """Print the time of one eval_series call through each layer (the numbers of docs/python.md)."""
    for size, number in ((4, 20000), (1000, 2000)):
        coeffs = [0.001 * i for i in range(size)]
        layers = (("pyo3", _native_pyo3.eval_series), ("ctypes", FUNCTIONS["eval_series"]))
        for name, function in layers:
            calls = timeit.repeat(lambda f=function, c=coeffs: f(c, 0.3), number=number, repeat=3)
            per_call = min(calls) / number * 1e6
            print(f"overhead: {name} eval_series {size} coefficients: {per_call:.2f} us")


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
