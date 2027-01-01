# Copyright (c) 2026 Kevin J. Rice
"""Check number selection without changing the public function names."""

from fractions import Fraction

import pyrmathcheb as rc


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


if __name__ == "__main__":
    test_large_integer_is_checked()
    test_fraction_selects_ratio()
    test_bool_is_refused()
    print("number form tests passed")
