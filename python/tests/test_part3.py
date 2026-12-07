# Copyright (c) 2026 Kevin J. Rice
"""Tests of the eight added series routines.

Bits against the Rust core are proved by capi/tests/more_series.rs.
"""

from pathlib import Path

import pytest
import ricemath_cheb as rc
from ricemath_cheb._errors import check
from ricemath_cheb._native import Detail

NAMES = (
    "series_multiply_x",
    "series_from_monomial",
    "series_to_monomial",
    "derivative_at",
)
NAMES += (
    "derivative_n",
    "integral_between",
    "clenshaw_curtis_weights",
    "fejer_weights",
)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_all_eight_routines_exist(suffix: str) -> None:
    """Given the package, when its names are read, then each routine and f32 twin is there."""
    for name in NAMES:
        assert callable(getattr(rc, name + suffix))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_multiply_x_of_one_is_x(suffix: str) -> None:
    """Given series 1, when multiplied by x, then it is x in both precisions."""
    out = [0.0, 0.0]
    getattr(rc, "series_multiply_x" + suffix)([1.0], out)
    assert out == [0.0, 1.0]


def _rows(base: str, suffix: str) -> list[list[str]]:
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / f"{base}{suffix}.tsv"
    return [line.split("\t") for line in path.read_text().splitlines() if not line.startswith("#")]


def _numbers(text: str) -> list[float]:
    return [] if not text or text == "-" else list(map(float, text.split(",")))


def _close(actual: list[float], oracle: list[float], bounds: list[float]) -> None:
    assert len(actual) == len(oracle) == len(bounds)
    for value, expected, bound in zip(actual, oracle, bounds, strict=True):
        assert abs(value - expected) <= bound, (value, expected, bound)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_extension_oracles(suffix: str) -> None:
    """Given independent extension rows, each declared twin meets its stored O bound."""
    counts: dict[str, int] = dict.fromkeys(NAMES, 0)
    for r in _rows("monomial", suffix):
        if r[1] == "error":
            continue
        out = [0.0] * len(_numbers(r[2]))
        args = [_numbers(r[1]), out]
        if r[0] == "series_to_monomial":
            args.append([0.0] * (2 * len(out) + 1))
        getattr(rc, r[0] + suffix)(*args)
        _close(out, _numbers(r[2]), [float(r[4]) * u for u in _numbers(r[3])])
        counts[r[0]] += 1
    for r in _rows("calculus2", suffix):
        if r[0] == "integral" or ":" in r[7]:
            continue
        f = getattr(rc, r[0] + suffix)
        args = [(float(r[1]), float(r[2])), _numbers(r[3])]
        if r[0] == "derivative_n":
            out = [0.0] * len(args[1])
            f(*args, int(r[6]), out)
        else:
            out = [
                f(
                    *args,
                    float(r[4]),
                    *([float(r[5])] if r[0] == "integral_between" else []),
                )
            ]
        _close(out, _numbers(r[7]), [float(r[9]) * float(r[10])] * len(out))
        counts[r[0]] += 1
    for r in _rows("quad_weights", suffix):
        if ":" in r[2]:
            continue
        for name, column in (("clenshaw_curtis_weights", 2), ("fejer_weights", 4)):
            out = [0.0] * int(r[1])
            getattr(rc, name + suffix)(out)
            _close(out, _numbers(r[column]), [float(r[6]) * float(r[7])] * len(out))
            counts[name] += 1
    assert all(counts.values()), counts


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_shared_fresh_oracle(suffix: str) -> None:
    """Given the Rust fresh stream, Python preserves its indices and independent bounds."""
    path = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    count = 0
    for line in path.read_text().splitlines():
        if line.startswith(("#", "fn\t")):
            continue
        r = line.split("\t")
        if r[1] != ("f32" if suffix else "f64"):
            continue
        f = getattr(rc, r[0] + suffix)
        n, x = int(r[2]), float(r[5])
        c, c2 = _numbers(r[6]), _numbers(r[7])
        points = r[0].startswith("chebyshev_points")
        if points or r[0] == "series_multiply":
            out = [0.0] * n
            f(*([] if points else [c, c2]), out)
            got = out[int(x)]
        else:
            args = [(float(r[3]), float(r[4])), c]
            got = f(*args, *([x] if r[0] == "eval_series_on" else []))
        eps = 2.0 ** (-23 if suffix else -52)
        bound = 4 * eps if points else 16 * eps * float(r[9])
        assert abs(got - float(r[8])) <= bound, line
        count += 1
    assert count == 152


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_six_reachable_error_categories(suffix: str) -> None:
    """Given invalid calls, each twin raises the independent category and field."""
    cases = (
        ("eval_series", ([1.0], float("nan")), rc.InvalidInputError, "x"),
        ("chebyshev_points_first", ([0.0] * 4098,), rc.TooLargeError, "out"),
        ("values_to_coeffs", ([1.0, 2.0], [0.0]), rc.LengthMismatchError, "coeffs"),
        (
            "from_fn",
            (lambda x: x, (-1.0, 1.0), [0.0] * 2, [0.0]),
            rc.SliceTooShortError,
            "work",
        ),
        ("eval_series", ([], 0.0), rc.EmptySliceError, "coeffs"),
        (
            "from_fn_adaptive",
            (abs, (-1.0, 1.0), 2.0**-40, [0.0] * 33, [0.0] * 33),
            rc.NoConvergenceError,
            "",
        ),
    )
    for kind, (name, args, category, field) in enumerate(cases, 1):
        with pytest.raises(category) as found:
            getattr(rc, name + suffix)(*args)
        assert found.value.kind == kind
        assert found.value.name == field


def test_boundary_error_decoding() -> None:
    """Given synthetic boundary details, decoding preserves the category and all marked fields."""
    for kind, category in (
        (7, rc.NullPointerError),
        (8, rc.PanicError),
        (9, rc.UnknownError),
    ):
        detail = Detail()
        detail.set = 31
        detail.expected, detail.found, detail.index = 7, 3, 2
        detail.expected_value, detail.found_value = 1.25, -0.5
        detail.field, detail.reason = b"out", b"synthetic boundary detail"
        with pytest.raises(category) as found:
            check(kind, detail)
        error = found.value
        assert (error.status, error.kind, error.name, error.reason) == (
            kind,
            kind,
            "out",
            "synthetic boundary detail",
        )
        assert (
            error.expected,
            error.found,
            error.index,
            error.expected_value,
            error.found_value,
        ) == (7, 3, 2, 1.25, -0.5)
