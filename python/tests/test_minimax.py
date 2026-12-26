# Copyright (c) 2026 Kevin J. Rice
"""Tests of the minimax (Remez) functions.

The reference file tests/data/remez.tsv is read in place.
"""

import functools
import math
from pathlib import Path

import pyrmathcheb as rc
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "remez.tsv"
BOUNDS = {"pi": math.pi, "pi/2": math.pi / 2}


def _power(p: int, x: float) -> float:
    return x**p


def _bound(text: str) -> float:
    return BOUNDS.get(text) or float(text)


def test_reference_rows() -> None:
    """Given the reference rows, when each is fitted, then the errors and coefficients agree."""
    rows = 0
    for line in DATA.read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        a, b, n, e_ref = _bound(f[1]), _bound(f[2]), int(f[3]), float(f[4])
        want = [float(s) for s in f[5].split(",") if s]
        c = [0.0] * (n + 1)
        work = [0.0] * rc.minimax_work_len(n)
        p = n + 1
        if f[0] == "exp_rel":
            r = rc.minimax_weighted(math.exp, lambda x: math.exp(-x), (a, b), c, work, tol=1e-8)
        else:
            fn = {
                "exp": math.exp,
                "sin": math.sin,
                "abs": abs,
                "monomial": functools.partial(_power, p),
            }[f[0]]
            r = rc.minimax(fn, (a, b), c, work, tol=1e-8)
        slack = 1e-8 * e_ref + 5e-14
        assert r.levelled_error <= e_ref + slack
        assert r.max_error >= e_ref - slack
        assert abs(r.levelled_error - e_ref) <= 2e-8 * e_ref + 5e-14
        for k, w in enumerate(want):
            assert abs(c[k] - w) <= 1e-7 * e_ref + 5e-14
        rows += 1
    assert rows == 29


def test_f32_runs() -> None:
    """Given exp at degree 4 in single precision, when fitted, then the error is small."""
    c = [0.0] * 5
    work = [0.0] * rc.minimax_work_len(4)
    r = rc.minimax_f32(math.exp, (-1.0, 1.0), c, work)
    assert 0 < r.max_error < 1e-3
    c2, w2 = [0.0] * 5, [0.0] * rc.minimax_work_len(4)
    r2 = rc.minimax_weighted_f32(math.exp, lambda _x: 1.0, (-1.0, 1.0), c2, w2)
    assert r2.max_error < 1e-3


def test_invalid_input_and_callback_error() -> None:
    """Given a degree above 50 or a raising callback, when called, then an error is raised."""
    with pytest.raises(rc.TooLargeError):
        rc.minimax_work_len(51)
    with pytest.raises(rc.InvalidInputError):
        rc.minimax(lambda _x: math.nan, (-1.0, 1.0), [0.0] * 3, [0.0] * 30)

    def boom(_x: float) -> float:
        raise ZeroDivisionError

    with pytest.raises(ZeroDivisionError):
        rc.minimax(boom, (-1.0, 1.0), [0.0] * 3, [0.0] * 30)
