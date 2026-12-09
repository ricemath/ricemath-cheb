# Copyright (c) 2026 Kevin J. Rice
"""Compare the error classes of pyrmathcheb._native_pyo3 with those of pyrmathcheb._errors.

Scenarios of python/tests/features/pyo3_errors.feature. Run with the standard library only:

    PYRMATHCHEB_PYO3_MODULE=target/pyo3/debug/lib_native_pyo3.so \
    RICEMATH_CHEB_LIB=target/release/libricemath_cheb_capi.so \
    PYTHONPATH=python python3 python/tests/test_pyo3_errors.py
"""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import sys
from typing import TYPE_CHECKING

from pyrmathcheb import _errors
from pyrmathcheb._native import Detail

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

CLASS_NAMES = (
    "ChebError",
    "InvalidInputError",
    "TooLargeError",
    "LengthMismatchError",
    "SliceTooShortError",
    "EmptySliceError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
FIELDS = (
    "status", "kind", "kind_name", "name", "reason", "position",
    "expected", "found", "index", "expected_value", "found_value",
)


def load_native() -> ModuleType:
    """Load the built extension under its package name."""
    path = os.environ["PYRMATHCHEB_PYO3_MODULE"]
    name = "pyrmathcheb._native_pyo3"
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    loader.exec_module(module)
    return module


NATIVE = load_native()
# The test hooks of the pyo3 module, read from its namespace: they are not public names.
RAISE_STATUS = vars(NATIVE)["_raise_status"]
RAISE_CORE = vars(NATIVE)["_raise_core"]


def ctypes_error(
    status: int,
    name: str,
    reason: str,
    expected: int | None = None,
    found: int | None = None,
) -> BaseException:
    """Return the exception that the ctypes layer raises for `status` and its detail."""
    detail = Detail()
    detail.code = status
    detail.field = name.encode()
    detail.reason = reason.encode()
    if expected is not None:
        detail.expected = expected
        detail.set |= 1
    if found is not None:
        detail.found = found
        detail.set |= 2
    try:
        _errors.check(status, detail)
    except _errors.ChebError as e:
        return e
    message = f"ctypes layer raised nothing for status {status}"
    raise AssertionError(message)


def pyo3_error(call: Callable[..., object], *args: object) -> BaseException:
    """Return the exception that a raising function of the pyo3 module raises."""
    try:
        call(*args)
    except NATIVE.ChebError as e:
        return e
    message = f"pyo3 module raised nothing for {args}"
    raise AssertionError(message)


def assert_same(ours: BaseException, theirs: BaseException) -> None:
    """Check the same class name, the same message and the same fields."""
    assert type(ours).__name__ == type(theirs).__name__, (type(ours), type(theirs))
    assert str(ours) == str(theirs), (str(ours), str(theirs))
    assert set(vars(ours)) == set(vars(theirs)), (vars(ours), vars(theirs))
    for field in FIELDS:
        assert getattr(ours, field) == getattr(theirs, field), (field, ours, theirs)


def test_classes_match() -> None:
    """Scenario: pyo3 error classes match the ctypes error classes."""
    for name in CLASS_NAMES:
        ours = getattr(NATIVE, name)
        theirs = getattr(_errors, name)
        assert isinstance(ours, type), name
        assert issubclass(ours, BaseException), name
        chain = [c.__name__ for c in ours.__mro__]
        assert chain == [c.__name__ for c in theirs.__mro__], (name, chain)
        assert ours.__module__ == "pyrmathcheb._native_pyo3", ours.__module__
    for kind in range(1, 10):
        ours = pyo3_error(RAISE_STATUS, kind, "x", "r", 3, 2)
        assert_same(ours, ctypes_error(kind, "x", "r", 3, 2))


def test_status_mapping() -> None:
    """Scenario: pyo3 maps each status to the ctypes error class."""
    for kind in range(1, 10):
        for position in (0, 1, 3):
            status = kind + 256 * position
            assert_same(
                pyo3_error(RAISE_STATUS, status, "coeffs", "why"),
                ctypes_error(status, "coeffs", "why"),
            )
    # The core errors: the Rust error gives the status of the C library.
    for kind in range(1, 7):
        for inputs, position in ((["coeffs"], 1), (["x", "coeffs"], 2), (["x"], 0)):
            ours = pyo3_error(RAISE_CORE, kind, inputs)
            name = "" if kind == 6 else "coeffs"
            want_position = 0 if kind == 6 else position
            status = kind + 256 * want_position
            assert ours.status == status, (kind, inputs, ours.status)
            theirs = ctypes_error(status, ours.name, ours.reason, ours.expected, ours.found)
            assert ours.name == name, ours.name
            assert_same(ours, theirs)


def test_unknown_status() -> None:
    """Scenario: pyo3 maps an unknown status to the fallback class."""
    for status in (9, 10, 99, 255, 256 + 77):
        ours = pyo3_error(RAISE_STATUS, status, "f", "")
        theirs = ctypes_error(status, "f", "")
        assert type(theirs) is _errors.UnknownError
        assert type(ours) is NATIVE.UnknownError
        assert_same(ours, theirs)


def main() -> None:
    """Run each test and print one line per test."""
    tests = [test_classes_match, test_status_mapping, test_unknown_status]
    for test in tests:
        test()
        print(f"ok {test.__name__}")
    print(f"pyo3 errors: {len(tests)} tests passed")


if __name__ == "__main__":
    main()
