# Copyright (c) 2026 Kevin J. Rice
"""Tests of part 2: result bits against the Rust core, callbacks and errors."""

from __future__ import annotations

import os
import struct
from pathlib import Path

import pytest
import ricemath_cheb as rc

RESULTS = os.environ.get("RICEMATH_CHEB_RESULTS")
SIZE = {"f64": "<d", "f32": "<f"}
PLAIN = {
    "values_to_coeffs",
    "coeffs_to_values",
    "values_first_to_coeffs",
    "coeffs_to_values_first",
    "barycentric_weights_first",
    "barycentric_weights_second",
    "barycentric_eval",
    "barycentric_eval_first",
    "roots",
    "from_fn",
    "from_fn_adaptive",
}
CALLBACKS = {"const3", "line", "poly5"}


def _rows() -> list[tuple[str, str, str, list[float], list[float]]]:
    """Two successful rows of each routine and precision, from one run of the Rust functions.

    The file is the output of `fixture_results`: arguments and results are hex bit patterns
    of f64 values. A value of an f32 row is an exact f32 value. Nothing is typed by hand.
    """
    if not RESULTS:
        return []
    taken: dict[tuple[str, str], int] = {}
    rows = []
    for line in Path(RESULTS).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[2] not in PLAIN or fields[6] != "0":
            continue
        if fields[2].startswith("from_fn") and fields[4] not in CALLBACKS:
            continue
        key = (fields[1], fields[2])
        if taken.get(key, 0) < 2:
            taken[key] = taken.get(key, 0) + 1
            numbers = [
                [struct.unpack(">d", bytes.fromhex(h))[0] for h in field.split(",") if h]
                for field in (fields[5], fields[7])
            ]
            rows.append((fields[1], fields[2], fields[4], numbers[0], numbers[1]))
    return rows


def _test_function(name: str, kind: str) -> object:
    """Return the test function with each operation rounded to the precision."""

    def rnd(v: float) -> float:
        return struct.unpack("<f", struct.pack("<f", v))[0] if kind == "f32" else v

    def const3(_t: float) -> float:
        return 3.0

    def line(t: float) -> float:
        return rnd(rnd(2.0 * t) - 1.0)

    def poly5(t: float) -> float:
        a = rnd(rnd(t * t) - 2.0)
        b = rnd(rnd(a * t) * t)
        return rnd(rnd(b + 0.5) * t)

    return {"const3": const3, "line": line, "poly5": poly5}[name]


def _call(name: str, kind: str, test: str, args: list[float]) -> list[float]:
    """Call the function with the arguments of a result row. Return its output values."""
    function = getattr(rc, name + ("_f32" if kind == "f32" else ""))
    match name:
        case "barycentric_weights_first" | "barycentric_weights_second":
            out = [0.0] * int(args[0])
            function(out)
        case "barycentric_eval" | "barycentric_eval_first":
            return [function(args[1:], args[0])]
        case "roots":
            size = max(len(args) - 3, 1)
            out = [0.0] * size
            count = function(tuple(args[:2]), args[2:], out, [0.0] * (size * size + 2 * size))
            return out[:count]
        case "from_fn":
            out = [0.0] * int(args[2])
            function(_test_function(test, kind), tuple(args[:2]), out, [0.0] * len(out))
        case "from_fn_adaptive":
            out = [0.0] * int(args[3])
            length = function(
                _test_function(test, kind),
                tuple(args[:2]),
                args[2],
                out,
                [0.0] * int(args[4]),
            )
            return out[:length]
        case _:
            out = [0.0] * len(args)
            function(args, out)
    return out


@pytest.mark.parametrize(
    ("kind", "routine", "test", "args", "expected"),
    _rows(),
    ids=lambda v: v if isinstance(v, str) else "",
)
def test_bits_of_rust_core(
    kind: str, routine: str, test: str, args: list[float], expected: list[float]
) -> None:
    """Given a result row of the Rust core, when the function runs, then the bits are equal."""
    packed = SIZE[kind]
    got = [struct.pack(packed, v) for v in _call(routine, kind, test, args)]
    assert got == [struct.pack(packed, v) for v in expected]


# The status, name and position that the C library gives: the position is the argument
# number plus one in the high byte of the status.
ERRORS = [
    (rc.barycentric_weights_first, ([],), rc.EmptySliceError, 261, "out", 0),
    (rc.barycentric_weights_second_f32, ([],), rc.EmptySliceError, 261, "out", 0),
    (rc.values_to_coeffs, ([], []), rc.EmptySliceError, 261, "values", 0),
    (rc.coeffs_to_values_first, ([], []), rc.EmptySliceError, 261, "coeffs", 0),
    (
        rc.roots,
        ((-1.0, 1.0), [0.0, 0.0], [0.0], [0.0] * 3),
        rc.InvalidInputError,
        513,
        "coeffs",
        1,
    ),
]


@pytest.mark.parametrize("case", ERRORS)
def test_error_fields(
    case: tuple[object, tuple[object, ...], type[rc.ChebError], int, str, int],
) -> None:
    """Given an error input, when a function runs, then it raises with the C fields."""
    function, args, error, status, name, position = case
    with pytest.raises(error) as caught:
        function(*args)  # type: ignore[operator]
    assert (caught.value.status, caught.value.name, caught.value.position) == (
        status,
        name,
        position,
    )
    assert isinstance(caught.value.reason, str)
    if caught.value.kind == rc.Kind.INVALID_INPUT:
        assert caught.value.reason


class _BoomError(Exception):
    """An error raised inside a callback."""


def test_callback_exception_is_raised_unchanged() -> None:
    """Given a callback that raises, when from_fn runs, then the same exception object rises."""
    error = _BoomError("boom")

    def bad(_t: float) -> float:
        raise error

    for function in (rc.from_fn, rc.from_fn_f32):
        with pytest.raises(_BoomError) as caught:
            function(bad, (-1.0, 1.0), [0.0] * 4, [0.0] * 4)
        assert caught.value is error


def test_callback_nan_is_a_c_error() -> None:
    """Given a callback that returns NaN, when from_fn runs, then the C error is raised."""
    with pytest.raises(rc.InvalidInputError) as caught:
        rc.from_fn(lambda _t: float("nan"), (-1.0, 1.0), [0.0] * 4, [0.0] * 4)
    assert caught.value.name == "f"
