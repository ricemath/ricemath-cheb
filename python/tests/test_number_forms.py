# Copyright (c) 2026 Kevin J. Rice
"""Check number selection without changing the public function names."""

import ast
import copy
import csv
import inspect
import struct
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathcheb as rc
from pyrmathcheb._functions import FUNCTIONS
from pyrmathcheb._number_dispatch import _wrap
from pyrmathcheb._number_forms import EXAMPLES, FORMS, INPUTS


def test_large_integer_is_checked() -> None:
    """Given an inexact integer, when a rounded form runs, then it raises."""
    for coeffs, x in (([2**53 + 1], 0), ([1.0], 2**53 + 1)):
        try:
            rc.eval_series(coeffs, x)
        except (ValueError, OverflowError):
            pass
        else:
            message = "rounded form accepted an integer that float cannot hold"
            raise AssertionError(message)


def test_fraction_selects_ratio() -> None:
    """Given fractions, when evaluation runs, then it accepts exact ratio inputs."""
    assert rc.eval_series([Fraction(1), Fraction(2)], Fraction(1, 2)) == 2.0


def test_bool_is_refused() -> None:
    """Given a bool real input, when evaluation runs, then it raises TypeError."""
    try:
        rc.eval_series([True], 0.0)
    except TypeError:
        pass
    else:
        message = "a bool is not a real input"
        raise AssertionError(message)


def _example(name: str) -> tuple:
    """Read a generated register expression with only its small Python vocabulary."""
    # The source is generated repository code, never external input.
    if name in {
        "chebyshev_points_first",
        "chebyshev_points_second",
        "barycentric_weights_first",
        "barycentric_weights_second",
        "clenshaw_curtis_weights",
        "fejer_weights",
    }:
        return ([0.0] * 3,)
    if name in {"fast_work_len", "minimax_work_len"}:
        return (3,)
    special = {
        "hessenberg_eigenvalues": ([1.0, 0.0, 0.0, 2.0], 2, [0.0] * 2, [0.0] * 2),
        "from_fn": (lambda t: t * t, (-1.0, 1.0), [0.0] * 3, [0.0] * 3),
        "minimax_weighted": (lambda t: t, lambda _t: 1.0, (-1.0, 1.0), [0.0] * 2, [0.0] * 23),
        "minimax": (lambda t: t, (-1.0, 1.0), [0.0] * 2, [0.0] * 23),
        "from_fn_adaptive": (lambda t: t * t, (-1.0, 1.0), 1e-12, [0.0] * 33, [0.0] * 33),
    }
    if name in special:
        return special[name]
    result = _expression(ast.parse("(" + EXAMPLES[name] + ",)", mode="eval").body)
    assert isinstance(result, tuple)
    return result


def _expression(node: ast.expr) -> object:
    """Read only literal numbers, lists, tuples, signs and list repeats."""
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, (ast.Tuple, ast.List)):
        values = [_expression(v) for v in node.elts]
        return tuple(values) if isinstance(node, ast.Tuple) else values
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        operand = _expression(node.operand)
        if isinstance(operand, (int, float)):
            return -operand
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mult):
        left, right = _expression(node.left), _expression(node.right)
        if isinstance(left, list) and isinstance(right, int):
            return left * right
    message = "unsupported example expression"
    raise ValueError(message)


def _convert(args: tuple, name: str, scalar: Callable) -> tuple:
    """Change only real input arguments; preserve sizes and output storage."""
    bound = inspect.signature(getattr(rc, name)).bind(*copy.deepcopy(args))
    if name == "minimax":
        rest = list(bound.arguments["args"])
        rest[0] = tuple(scalar(v) for v in rest[0])
        bound.arguments["args"] = tuple(rest)
        bound.arguments["tol"] = scalar(1e-3)
    else:
        for param, kind in INPUTS[name]:
            value = bound.arguments[param]
            bound.arguments[param] = [scalar(v) for v in value] if kind in "SIH" else scalar(value)
    return bound.args, bound.kwargs


def test_register_coverage() -> None:
    """Given each table form, when checked, then a callable or page reason exists."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        name = row["function"]
        if not hasattr(rc, name):
            assert f"`{name}`" in page, name
            continue
        assert FORMS[name] == (row["f32"], row["ratio"], row["integer"]), name
        if row["f32"] != "-":
            assert callable(getattr(rc, name + "_f32")), name
        if row["ratio"] != "-":
            assert name in EXAMPLES, name
    assert not any(name.endswith(("_ratio", "_i64")) for name in vars(rc)["__all__"])


def _compare_outputs(name: str, plain_args: tuple, single_args: tuple) -> None:
    """Compare result buffers; scratch has no promised value after a call."""
    labels = list(inspect.signature(getattr(rc, name)).parameters)
    for index, (before, after) in enumerate(zip(plain_args, single_args, strict=True)):
        if name.startswith("minimax"):
            if index == len(plain_args) - 1:
                continue
        elif labels[index] == "work":
            continue
        if isinstance(before, list):
            assert len(before) == len(after), name
            assert all(
                abs(a - b) <= 1e-5 * max(1.0, abs(a)) for a, b in zip(before, after, strict=True)
            ), name


def test_register_examples() -> None:
    """Given each register example, when forms run, then plain and ratio results agree."""
    for name in FORMS:
        if name.endswith("_batch"):
            continue  # batch calls take buffers and have no number selection
        args = _example(name)
        plain_args = copy.deepcopy(args)
        plain = getattr(rc, name)(*plain_args)
        if FORMS[name][0] == "-":
            continue
        single_args = copy.deepcopy(args)
        single = getattr(rc, name + "_f32")(*single_args)
        if isinstance(plain, float):
            assert abs(plain - single) <= 1e-5 * max(1.0, abs(plain)), name
        _compare_outputs(name, plain_args, single_args)
        if FORMS[name][1] == "-":
            continue
        exact_args, exact_kwargs = _convert(args, name, Fraction)
        assert getattr(rc, name)(*exact_args, **exact_kwargs) == plain, name
        if name == "from_fn_adaptive":
            # Its tolerance must remain positive and less than one.
            assert (
                rc.from_fn_adaptive(
                    lambda t: t * t, (-1, 1), Fraction(1, 10**12), [0.0] * 33, [0.0] * 33
                )
                == plain
            )
            continue
        integer_args, integer_kwargs = _convert(args, name, int)
        float_args, float_kwargs = _convert(args, name, lambda v: float(int(v)))
        assert getattr(rc, name)(*integer_args, **integer_kwargs) == getattr(rc, name)(
            *float_args, **float_kwargs
        ), name


def test_denominator_and_ranges() -> None:
    """Given invalid exact inputs or f32 overflow, when converted, then they raise."""
    cases = (
        (lambda: Fraction(1, 0), ZeroDivisionError),
        (lambda: rc.eval_series_f32([1e40], 0.0), OverflowError),
        (lambda: rc.eval_series([Fraction(2**63)], Fraction(0)), OverflowError),
        (lambda: rc.eval_series([Fraction(2**53 + 1)], Fraction(0)), ValueError),
        (lambda: rc.eval_series([Fraction(1)], Fraction(1, 2**63 + 1)), OverflowError),
    )
    for call, error in cases:
        try:
            call()
        except error:
            pass
        else:
            message = f"expected {error.__name__}"
            raise AssertionError(message)


def test_numpy_selection_without_import() -> None:
    """Given all float32 inputs, when called, then only the f32 backend runs."""

    class Float32(float):
        pass

    class Numpy:
        float32 = Float32

    calls = []

    def plain(coeffs: object, x: object) -> str:
        assert coeffs
        assert x == 0
        calls.append("plain")
        return "plain"

    def single(coeffs: object, x: object) -> str:
        assert coeffs
        assert x == 0
        calls.append("single")
        return "single"

    namespace = {"eval_series": plain, "eval_series_f32": single}
    call = _wrap(namespace, "eval_series", INPUTS["eval_series"], FORMS["eval_series"])
    with patch.dict(sys.modules, {"numpy": Numpy}):
        assert call([Float32(1)], Float32(0)) == "single"
        assert call([1.0], Float32(0)) == "plain"
    assert calls == ["single", "plain"]


def test_all_float32_inputs() -> None:
    """Given float32 real inputs for each callable, when dispatched, then f32 bits agree."""

    class Float32(float):
        pass

    class Numpy:
        float32 = Float32

    with patch.dict(sys.modules, {"numpy": Numpy}):
        for name in FORMS:
            if not INPUTS[name]:
                continue
            args = _example(name)
            # Callback outputs do not select precision; their real parameters do.
            if name in {"minimax", "minimax_weighted"}:
                position = 2 if name == "minimax_weighted" else 1
                args = list(args)
                args[position] = tuple(Float32(v) for v in args[position])
                args = tuple(args)
                kwargs = {"tol": Float32(1e-3)}
            else:
                args, kwargs = _convert(args, name, Float32)
            single_args, single_kwargs = copy.deepcopy((args, kwargs))
            automatic = getattr(rc, name)(*args, **kwargs)
            explicit = getattr(rc, name + "_f32")(*single_args, **single_kwargs)
            assert automatic == explicit, name
            assert args == single_args, name


def test_plain_bits_and_backend() -> None:
    """Given float inputs, when dispatched, then the existing backend gives the same bits."""
    want = FUNCTIONS["eval_series"]([1.1, 2.3, 4.5], 0.123)
    got = rc.eval_series([1.1, 2.3, 4.5], 0.123)
    assert struct.pack("d", got) == struct.pack("d", want)


if __name__ == "__main__":
    for _name, _test in sorted(globals().items()):
        if _name.startswith("test_"):
            _test()
            print(f"ok {_name}")
