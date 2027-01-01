# Copyright (c) 2026 Kevin J. Rice
"""Compare the functions of pyrmathcheb._native_pyo3 with those of the ctypes layer.

Scenarios of python/tests/features/pyo3_parity.feature and the scenario 'no unsafe and no numpy
crate' of python/tests/features/pyo3_package.feature. Run with the standard library only:

    PYRMATHCHEB_PYO3_MODULE=target/pyo3/debug/lib_native_pyo3.so \
    RICEMATH_CHEB_LIB=target/release/libricemath_cheb_capi.so \
    PYTHONPATH=python python3 python/tests/test_pyo3_parity.py
"""

from __future__ import annotations

import array
import ast
import importlib
import inspect
import math
import struct
import sys
import time
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathcheb
from pyrmathcheb._functions import FUNCTIONS

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from types import ModuleType

sys.path.insert(0, str(Path(__file__).resolve().parent))
_errors_test = importlib.import_module("test_pyo3_errors")
NATIVE, assert_same = _errors_test.NATIVE, _errors_test.assert_same

ROOT = Path(__file__).resolve().parents[2]
SUFFIXES = ("", "_f32")
NAN = float("nan")


def public_functions(module: ModuleType) -> set[str]:
    """Return the public callables of a module that are not classes."""
    return {
        name
        for name in dir(module)
        if not name.startswith("_")
        and callable(getattr(module, name))
        and not isinstance(getattr(module, name), type)
    }


def shape(signature: inspect.Signature) -> list[tuple[str, object, object]]:
    """Return the names, kinds and defaults of the parameters."""
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def test_names() -> None:
    """Scenario: every ctypes public name exists in pyo3."""
    for name in pyrmathcheb.__all__:
        # Minimax and batch functions run over C in both backends.
        skipped = ("LibraryNotFoundError", "Kind", "Minimax")
        if name in pyrmathcheb.BATCH_FUNCTIONS:
            assert getattr(pyrmathcheb, name) is pyrmathcheb.BATCH_FUNCTIONS[name], name
            continue
        if name in skipped or name in pyrmathcheb.MINIMAX_FUNCTIONS:
            continue
        assert hasattr(NATIVE, name), name


def test_signatures() -> None:
    """Scenario: signatures and defaults are equal."""
    for name, theirs in FUNCTIONS.items():
        ours = getattr(NATIVE, name)
        assert shape(inspect.signature(ours)) == shape(inspect.signature(theirs)), name
        assert inspect.signature(theirs) == theirs.__signature__  # type: ignore[attr-defined]
        assert theirs.__name__ == theirs.__qualname__ == name
        assert theirs.__doc__, name
        if name.removesuffix("_f32") in {"values_to_coeffs", "coeffs_to_values", "eval_series"}:
            assert "std_dev" in theirs.__doc__, name


def test_forms() -> None:
    """Scenario: f64 and f32 forms are equal, and no other forms."""
    assert public_functions(NATIVE) == set(FUNCTIONS), public_functions(NATIVE) ^ set(FUNCTIONS)
    bases = {name.removesuffix("_f32") for name in FUNCTIONS}
    for base in bases:
        for suffix in SUFFIXES:
            assert f"{base}{suffix}" in FUNCTIONS, base
            assert hasattr(NATIVE, f"{base}{suffix}"), base


def failing_cases() -> list[tuple[str, Callable[[], tuple[object, ...]]]]:
    """Return the calls that fail in the ctypes layer: (name, argument maker)."""
    return [
        ("eval_series", lambda: ([], 0.5)),
        ("eval_series", lambda: ([1.0, NAN], 0.5)),
        ("eval_series", lambda: ([1.0], NAN)),
        ("eval_series_on", lambda: ((1.0, 1.0), [1.0], 0.0)),
        ("eval_series_on", lambda: ((-1.0, NAN), [1.0], 0.0)),
        ("chebyshev_points_first", lambda: ([],)),
        ("derivative", lambda: ((-1.0, 1.0), [1.0, 2.0], [0.0])),
        ("integral", lambda: ((-1.0, 1.0), [1.0, 2.0], [0.0, 0.0])),
        ("definite_integral", lambda: ((-1.0, 1.0), [])),
        ("series_add", lambda: ([], [1.0], [0.0])),
        ("series_add", lambda: ([1.0], [], [0.0])),
        ("series_multiply", lambda: ([1.0], [1.0], [])),
        ("hessenberg_eigenvalues", lambda: ([], 0, [], [])),
        ("hessenberg_eigenvalues", lambda: ([1.0, 2.0], 2, [0.0, 0.0], [0.0, 0.0])),
        ("values_to_coeffs", lambda: ([1.0, 2.0], [0.0])),
        ("coeffs_to_values_first", lambda: ([], [])),
        ("barycentric_weights_second", lambda: ([],)),
        ("barycentric_eval", lambda: ([1.0, 2.0], NAN)),
        ("roots", lambda: ((-1.0, 1.0), [0.0, 0.0, 1.0], [], [])),
        ("roots", lambda: ((-1.0, 1.0), [NAN], [0.0], [0.0])),
        ("series_to_monomial", lambda: ([1.0, 2.0], [0.0], [0.0])),
        ("derivative_at", lambda: ((-1.0, 1.0), [1.0], NAN)),
        ("derivative_n", lambda: ((-1.0, 1.0), [1.0, 2.0], 1, [0.0])),
        ("integral_between", lambda: ((-1.0, 1.0), [1.0], 0.0, NAN)),
        ("fejer_weights", lambda: ([],)),
        ("from_fn", lambda: (math.cos, (-1.0, 1.0), [], [])),
        ("from_fn", lambda: (math.cos, (2.0, 1.0), [0.0] * 4, [0.0] * 4)),
        ("from_fn_adaptive", lambda: (math.cos, (-1.0, 1.0), NAN, [0.0] * 8, [0.0] * 8)),
        ("from_fn_adaptive", lambda: (math.exp, (-1.0, 1.0), 0.0, [0.0] * 3, [0.0] * 3)),
    ]


# The exceptions that the tested calls raise: the error classes of both layers, a wrong item
# type (TypeError) and the exception of the callback of test_callback_error (KeyError).
EXPECTED_ERRORS = (pyrmathcheb.ChebError, NATIVE.ChebError, TypeError, KeyError)


def raised(call: Callable[..., object], args: Sequence[object]) -> BaseException:
    """Return the exception of `call(*args)`."""
    try:
        call(*args)
    except EXPECTED_ERRORS as e:
        return e
    message = f"{call.__name__} raised nothing for {args}"
    raise AssertionError(message)


def test_failing_inputs() -> None:
    """Scenario: failing inputs raise the same error class with the same fields."""
    for name, make in failing_cases():
        for suffix in SUFFIXES:
            full = f"{name}{suffix}"
            theirs = raised(FUNCTIONS[full], make())
            ours = raised(getattr(NATIVE, full), make())
            assert isinstance(theirs, pyrmathcheb.ChebError), (full, theirs)
            assert_same(ours, theirs)


def test_callback_error() -> None:
    """An exception in the callable is raised again, as in the ctypes layer."""

    def bad(_t: float) -> float:
        message = "callback"
        raise KeyError(message)

    for suffix in SUFFIXES:
        theirs = raised(FUNCTIONS[f"from_fn{suffix}"], (bad, (-1.0, 1.0), [0.0] * 4, [0.0] * 4))
        ours = raised(getattr(NATIVE, f"from_fn{suffix}"), (bad, (-1.0, 1.0), [0.0] * 4, [0.0] * 4))
        assert type(ours) is type(theirs) is KeyError


def test_same_results() -> None:
    """Valid calls give the same values and the same outputs in both layers."""
    calls = [
        ("eval_series", lambda: ([1.0, 0.5, 0.25], 0.3)),
        ("integral_between", lambda: ((-1.0, 2.0), [1.0, 0.5], 0.0, 1.0)),
        ("integral", lambda: ((-1.0, 1.0), [1.0, 2.0], [0.0, 0.0, 0.0])),
        ("roots", lambda: ((-1.0, 1.0), [0.0, 0.0, 1.0], [0.0] * 2, [0.0] * 8)),
        ("from_fn", lambda: (math.cos, (-1.0, 1.0), [0.0] * 6, [0.0] * 6)),
        ("from_fn_adaptive", lambda: (math.cos, (-1.0, 1.0), 1e-6, [0.0] * 64, [0.0] * 64)),
        ("hessenberg_eigenvalues", lambda: ([0.0, 1.0, 1.0, 0.0], 2, [0.0] * 2, [0.0] * 2)),
    ]
    for name, make in calls:
        for suffix in SUFFIXES:
            theirs_args, ours_args = make(), make()
            theirs = FUNCTIONS[f"{name}{suffix}"](*theirs_args)
            ours = getattr(NATIVE, f"{name}{suffix}")(*ours_args)
            assert ours == theirs, (name, suffix, ours, theirs)
            assert ours_args == theirs_args, (name, suffix, ours_args, theirs_args)


def test_buffers() -> None:
    """Scenario: slice inputs come through the buffer protocol."""
    want = FUNCTIONS["eval_series"]([1.0, 0.5], 0.3)
    packed = struct.pack("2d", 1.0, 0.5)
    for given in (
        array.array("d", [1.0, 0.5]),
        memoryview(packed).cast("d"),
        memoryview(array.array("d", [1.0, 0.5])),
    ):
        assert NATIVE.eval_series(given, 0.3) == want
    assert NATIVE.eval_series_f32(array.array("f", [1.0, 0.5]), 0.3) == FUNCTIONS[
        "eval_series_f32"
    ]([1.0, 0.5], 0.3)
    out = array.array("d", [0.0] * 3)
    NATIVE.chebyshev_points_second(out)
    ref = [0.0] * 3
    FUNCTIONS["chebyshev_points_second"](ref)
    assert list(out) == ref
    # A wrong item format raises TypeError, the class that ctypes raises for a wrong item type.
    assert type(raised(FUNCTIONS["eval_series"], (["x"], 0.3))) is TypeError
    for wrong in (packed, array.array("f", [1.0]), array.array("i", [1]), memoryview(packed)):
        assert type(raised(NATIVE.eval_series, (wrong, 0.3))) is TypeError, wrong
    assert type(raised(NATIVE.eval_series_f32, (array.array("d", [1.0]), 0.3))) is TypeError


def test_no_unsafe_no_numpy() -> None:
    """Scenario: no unsafe and no numpy crate."""
    for path in sorted((ROOT / "python" / "pyo3" / "src").rglob("*.rs")):
        assert "unsafe" not in path.read_text(), path
    toml = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text()
    assert "numpy" not in toml


def test_stubs() -> None:
    """Scenario: stubs match the pyo3 module."""
    tree = ast.parse((ROOT / "python" / "pyrmathcheb" / "_native_pyo3.pyi").read_text())
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    assert set(stubs) == public_functions(NATIVE), set(stubs) ^ public_functions(NATIVE)
    for name, node in stubs.items():
        params = inspect.signature(getattr(NATIVE, name)).parameters
        assert [a.arg for a in node.args.args] == list(params), name
        assert len(node.args.defaults) == sum(
            p.default is not inspect.Parameter.empty for p in params.values()
        ), name
        assert not node.args.kwonlyargs, name


def test_uncertainty() -> None:
    """Given independent sample errors, both backends keep value bits and sum variances."""
    for suffix in SUFFIXES:
        for module in (NATIVE, pyrmathcheb):
            forward = getattr(module, "values_to_coeffs" + suffix)
            inverse = getattr(module, "coeffs_to_values" + suffix)
            evaluate = getattr(module, "eval_series" + suffix)
            data = [1.0, -0.5, 2.0]
            plain, uncertain = [0.0] * 3, [0.0] * 3
            forward(data, plain)
            std = forward(data, uncertain, std_dev=[0.1, 0.2, 0.3])
            assert [struct.pack(">d", x) for x in plain] == [
                struct.pack(">d", x) for x in uncertain
            ]
            variance = [0.0] * 3
            for j, sd in enumerate((0.1, 0.2, 0.3)):
                basis, column = [0.0] * 3, [0.0] * 3
                basis[j] = 1.0
                forward(basis, column)
                for k in range(3):
                    variance[k] += (column[k] * sd) ** 2
            tolerance = 1e-6 if suffix else 1e-14
            assert all(abs(std[k] ** 2 - variance[k]) < tolerance for k in range(3))
            assert inverse(data, uncertain, std_dev=0.0) == [0.0] * 3
            val, sd = evaluate(data, 0.25, std_dev=0.0)
            assert struct.pack(">d", val) == struct.pack(">d", evaluate(data, 0.25))
            assert sd == 0.0
            for bad in (-0.1, math.nan, math.inf, [0.1, 0.2]):
                try:
                    forward(data, uncertain, std_dev=bad)
                except (NATIVE.ChebError, pyrmathcheb.ChebError) as error:
                    field = error.name
                else:
                    message = "invalid std_dev accepted"
                    raise AssertionError(message)
                assert field == "std_dev"


def main() -> None:
    """Run each test and print one line per test."""
    start = time.monotonic()
    tests = [
        test_names,
        test_signatures,
        test_forms,
        test_failing_inputs,
        test_callback_error,
        test_same_results,
        test_buffers,
        test_no_unsafe_no_numpy,
        test_stubs,
        test_uncertainty,
    ]
    for test in tests:
        test()
        print(f"ok {test.__name__}")
    elapsed = time.monotonic() - start
    assert elapsed < 60, elapsed
    print(f"pyo3 parity: {len(tests)} tests passed in {elapsed:.2f} s")


if __name__ == "__main__":
    main()
