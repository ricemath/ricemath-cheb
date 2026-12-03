# Copyright (c) 2026 Kevin J. Rice
"""Tests of the eight added series routines. Bits against the Rust core are proved by capi/tests/more_series.rs."""

import pytest
import ricemath_cheb as rc

NAMES = ("series_multiply_x", "series_from_monomial", "series_to_monomial", "derivative_at")
NAMES += ("derivative_n", "integral_between", "clenshaw_curtis_weights", "fejer_weights")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_all_eight_routines_exist(suffix: str) -> None:
    """Given the package, when its names are read, then each routine and f32 twin is there."""
    for name in NAMES:
        assert callable(getattr(rc, name + suffix))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_multiply_x_of_one_is_x(suffix: str) -> None:
    """Given the series 1, when it is multiplied by x, then the series is x (exact in both precisions)."""
    out = [0.0, 0.0]
    getattr(rc, "series_multiply_x" + suffix)([1.0], out)
    assert out == [0.0, 1.0]

