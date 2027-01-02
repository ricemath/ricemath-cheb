# Copyright (c) 2026 Kevin J. Rice
"""Batch calls accept double buffers and keep scalar bits, including after errors."""

import ctypes
import math
import struct
import sys
from array import array
from collections.abc import Callable

import pyrmathcheb as rc


def _error(function: Callable[..., None], *args: object) -> rc.ChebError:
    """Return the public error for an invalid batch input."""
    try:
        function(*args)
    except rc.ChebError as error:
        return error
    message = "invalid input accepted"
    raise AssertionError(message)


def test_batch_buffers() -> None:
    """Given double buffers, when batched, then every result has the scalar bits."""
    coeffs = array("d", [0.5, -1.25, 0.75, 0.125])
    for n in (0, 1, 63, 64, 65, 200):
        xs = array("d", (-1 + 2 * i / max(n - 1, 1) for i in range(n)))
        for interval in (None, (-2.0, 6.0)):
            out = array("d", [0.0]) * n
            if interval is None:
                rc.eval_series_batch(memoryview(coeffs).toreadonly(), xs, out)
                expected = []
                for x in xs:
                    value = rc.eval_series(coeffs, x)
                    assert isinstance(value, float)
                    expected.append(value)
            else:
                rc.eval_series_on_batch(interval, coeffs, xs, out)
                expected = [rc.eval_series_on(interval, coeffs, x) for x in xs]
            assert out.tobytes() == array("d", expected).tobytes()
    storage = array("d", [0.0]) * 6
    rc.eval_series_batch(
        coeffs,
        memoryview(array("d", [0, 9, 1, 9, -1, 9]))[::2],
        memoryview(storage)[::2],
    )
    expected = []
    for x in (0, 1, -1):
        value = rc.eval_series(coeffs, x)
        assert isinstance(value, float)
        expected.append(value)
    assert storage[::2] == array("d", expected)
    assert storage[1::2] == array("d", [0.0]) * 3


def test_ctypes_buffers() -> None:
    """Given ctypes double buffers, when strided, then results match scalar bits."""
    coeffs = (ctypes.c_double * 2)(1.0, 2.0)
    xs = (ctypes.c_double * 6)(0, 9, 0.5, 9, 1, 9)
    out = (ctypes.c_double * 6)()
    rc.eval_series_batch(coeffs, memoryview(xs)[::2], memoryview(out)[::2])
    assert list(out) == [1, 0, 2, 0, 3, 0]


def test_reversed_and_shared_buffers() -> None:
    """Given shared reversed buffers, when batched, then reads precede result writes."""
    coeffs = array("d", [0.5, -1.25, 0.75, 0.125])
    for interval in (None, (-2.0, 6.0)):
        storage = array("d", [-1.0, -0.5, 0.0, 0.5, 1.0])
        points = memoryview(storage)[::-1]
        expected = array("d")
        for point in points:
            value = (
                rc.eval_series(coeffs, point)
                if interval is None
                else rc.eval_series_on(interval, coeffs, point)
            )
            assert isinstance(value, float)
            expected.append(value)
        if interval is None:
            rc.eval_series_batch(coeffs, points, storage)
        else:
            rc.eval_series_on_batch(interval, coeffs, points, storage)
        assert storage.tobytes() == expected.tobytes()


def test_batch_errors() -> None:
    """Given one bad point, when batched, then other rows finish and its index is raised."""
    for interval in (None, (-2.0, 6.0)):
        for bad in (math.nan, math.inf, -math.inf):
            xs = array("d", [0.0, bad, 0.5])
            out = array("d", [0.0]) * 3
            if interval is None:
                error = _error(rc.eval_series_batch, array("d", [1.0, 2.0]), xs, out)
            else:
                error = _error(rc.eval_series_on_batch, interval, array("d", [1.0, 2.0]), xs, out)
            assert isinstance(error, rc.InvalidInputError)
            assert error.index == 1
            assert math.isnan(out[1])
            for i in (0, 2):
                expected = (
                    rc.eval_series([1.0, 2.0], xs[i])
                    if interval is None
                    else rc.eval_series_on(interval, [1.0, 2.0], xs[i])
                )
                assert struct.pack("d", out[i]) == struct.pack("d", expected)


def test_batch_lengths() -> None:
    """Given unequal lengths, when called, then raise and keep the output buffer."""
    xs = array("d", [0, 0.5, 1])
    for interval in (None, (-2.0, 6.0)):
        for length in (0, 2, 4):
            out = array("d", [7.0]) * length
            if interval is None:
                error = _error(rc.eval_series_batch, array("d", [1.0]), xs, out)
            else:
                error = _error(rc.eval_series_on_batch, interval, array("d", [1.0]), xs, out)
            assert isinstance(error, rc.LengthMismatchError)
            assert out == array("d", [7.0]) * length


def test_finite_point_result_error() -> None:
    """Given finite overflow at one row, when batched, then its error keeps the index."""
    coeffs = array("d", [0.5, -1.25, 0.75, 0.125, -0.0625])
    xs = array("d", [0.0, sys.float_info.max, 0.5])
    for interval in (None, (-1.0, 1.0)):
        out = array("d", [0.0]) * 3
        if interval is None:
            error = _error(rc.eval_series_batch, coeffs, xs, out)
        else:
            error = _error(rc.eval_series_on_batch, interval, coeffs, xs, out)
        assert isinstance(error, rc.InvalidInputError)
        assert error.index == 1
        assert math.isnan(out[1])
        for i in (0, 2):
            expected = (
                rc.eval_series(coeffs, xs[i])
                if interval is None
                else rc.eval_series_on(interval, coeffs, xs[i])
            )
            assert struct.pack("d", out[i]) == struct.pack("d", expected)


if __name__ == "__main__":
    test_batch_buffers()
    test_ctypes_buffers()
    test_reversed_and_shared_buffers()
    test_batch_errors()
    test_batch_lengths()
    test_finite_point_result_error()
    print("batch buffers: OK")
