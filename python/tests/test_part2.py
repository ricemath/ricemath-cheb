# Copyright (c) 2026 Kevin J. Rice
"""Tests of part 2: result bits against the Rust core, callbacks and errors."""

from __future__ import annotations

import pytest
import ricemath_cheb as rc
from test_replay import Row, compare_row, sample_rows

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


@pytest.mark.parametrize("row", sample_rows(PLAIN), ids=lambda row: f"{row.kind}-{row.name}")
def test_bits_of_rust_core(row: Row) -> None:
    """Given a Rust result row, when replayed, then the result bits and count agree."""
    compare_row(row)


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
