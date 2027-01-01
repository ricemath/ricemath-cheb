# Copyright (c) 2026 Kevin J. Rice
"""Batch calls accept double buffers and keep scalar bits, including after errors."""

import math
import struct
import unittest
from array import array

import pyrmathcheb as rc


def test_batch_buffers() -> None:
    """Given double buffers, when batched, then every result has the scalar bits."""
    coeffs = array("d", [0.5, -1.25, 0.75, 0.125])
    for n in (0, 1, 63, 64, 65, 200):
        xs = array("d", (-1 + 2 * i / max(n - 1, 1) for i in range(n)))
        for interval in (None, (-2.0, 6.0)):
            out = array("d", [0.0]) * n
            if interval is None:
                rc.eval_series_batch(memoryview(coeffs).toreadonly(), xs, out)
                expected = [rc.eval_series(coeffs, x) for x in xs]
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
    assert storage[::2] == array("d", [rc.eval_series(coeffs, x) for x in (0, 1, -1)])
    assert storage[1::2] == array("d", [0.0]) * 3


def test_batch_errors() -> None:
    """Given one bad point, when batched, then other rows finish and its index is raised."""
    for interval in (None, (-2.0, 6.0)):
        for bad in (math.nan, math.inf, -math.inf):
            xs = array("d", [0.0, bad, 0.5])
            out = array("d", [0.0]) * 3
            with unittest.TestCase().assertRaises(rc.InvalidInputError) as caught:
                if interval is None:
                    rc.eval_series_batch(array("d", [1.0, 2.0]), xs, out)
                else:
                    rc.eval_series_on_batch(interval, array("d", [1.0, 2.0]), xs, out)
            assert caught.exception.index == 1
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
            with unittest.TestCase().assertRaises(rc.LengthMismatchError):
                if interval is None:
                    rc.eval_series_batch(array("d", [1.0]), xs, out)
                else:
                    rc.eval_series_on_batch(interval, array("d", [1.0]), xs, out)
            assert out == array("d", [7.0]) * length


if __name__ == "__main__":
    test_batch_buffers()
    test_batch_errors()
    test_batch_lengths()
    print("batch buffers: OK")
