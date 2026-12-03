# Copyright (c) 2026 Kevin J. Rice
"""Tests of the eight added series routines: result bits against the Rust core.

The file in RICEMATH_CHEB_MORE_RESULTS is the output of the capi example `more_series_results`,
made from the fixtures in tests/data. Nothing is typed by hand.
"""

from __future__ import annotations

import os
import struct
from pathlib import Path

import pytest
import ricemath_cheb as rc

RESULTS = os.environ.get("RICEMATH_CHEB_MORE_RESULTS")
SIZE = {"f64": "<d", "f32": "<f"}


def _numbers(field: str) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in field.split(",") if h]


def _rows() -> list[tuple[str, str, list[float], list[float]]]:
    if not RESULTS:
        return []
    rows = []
    for line in Path(RESULTS).read_text().splitlines():
        kind, name, given, wanted = line.split("\t")
        rows.append((kind, name, _numbers(given), _numbers(wanted)))
    return rows


def _call(name: str, kind: str, args: list[float], size: int) -> list[float]:
    function = getattr(rc, name + ("_f32" if kind == "f32" else ""))
    out = [0.0] * size
    match name:
        case "series_multiply_x" | "series_from_monomial":
            function(args, out)
        case "series_to_monomial":
            function(args, out, [0.0] * (2 * len(args) + 1))
        case "derivative_at":
            return [function(tuple(args[:2]), args[3:], args[2])]
        case "derivative_n":
            function(tuple(args[:2]), args[3:], int(args[2]), out)
        case "integral_between":
            return [function(tuple(args[:2]), args[4:], args[2], args[3])]
        case _:
            out = [0.0] * int(args[0])
            function(out)
    return out


@pytest.mark.parametrize(("kind", "name", "args", "expected"), _rows())
def test_bits_of_rust_core(kind: str, name: str, args: list[float], expected: list[float]) -> None:
    """Given a fixture row, when the Python call runs, then the bits equal the Rust core."""
    packed = SIZE[kind]
    got = [struct.pack(packed, v) for v in _call(name, kind, args, len(expected))]
    assert got == [struct.pack(packed, v) for v in expected]


def test_all_eight_routines_and_twins_exist() -> None:
    """Given the package, when its names are read, then each routine and f32 twin is there."""
    for name in (
        "series_multiply_x",
        "series_from_monomial",
        "series_to_monomial",
        "derivative_at",
        "derivative_n",
        "integral_between",
        "clenshaw_curtis_weights",
        "fejer_weights",
    ):
        assert callable(getattr(rc, name))
        assert callable(getattr(rc, name + "_f32"))
