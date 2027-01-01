# Copyright (c) 2026 Kevin J. Rice
"""Batch evaluation through C, with caller-owned double buffers."""

from __future__ import annotations

import ctypes
import struct
import sys
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from _typeshed import ReadableBuffer

from pyrmathcheb._errors import ChebError, check
from pyrmathcheb._native import LIB, PRECISIONS, Detail

_KINDS = PRECISIONS[""][1]
for _name in ("eval_series_batch", "eval_series_on_batch"):
    _function = getattr(LIB, f"rm_cheb_{_name}")
    _function.restype = ctypes.c_int32
    _function.argtypes = ([_KINDS["I"]] if _name == "eval_series_on_batch" else []) + [
        _KINDS["S"],
        _KINDS["S"],
        _KINDS["M"],
        ctypes.POINTER(ctypes.c_size_t),
        ctypes.POINTER(Detail),
    ]


def _buffer(value: object, *, writable: bool = False) -> memoryview:
    """Accept a one-dimensional buffer of doubles, including strided views."""
    buffer: ReadableBuffer = cast("ReadableBuffer", value)
    view = memoryview(buffer)
    if view.ndim != 1 or view.format not in ("d", "@d", "=d", "<d", ">d"):
        message = "a one-dimensional buffer of doubles is required"
        raise TypeError(message)
    if writable and view.readonly:
        message = "the result buffer must be writable"
        raise TypeError(message)
    return view


def _call(
    name: str, lead: tuple[object, ...], coeffs: object, points: object, out: object
) -> None:
    """Copy buffers to disjoint C storage, then copy results before raising an error."""
    c, x, result = _buffer(coeffs), _buffer(points), _buffer(out, writable=True)
    hc = (ctypes.c_double * len(c))(
        *(v[0] for v in struct.iter_unpack(c.format, c.tobytes()))
    )
    hx = (ctypes.c_double * len(x))(
        *(v[0] for v in struct.iter_unpack(x.format, x.tobytes()))
    )
    ho = (ctypes.c_double * len(result))(
        *(v[0] for v in struct.iter_unpack(result.format, result.tobytes()))
    )
    detail = Detail()
    bad_index = ctypes.c_size_t(len(x))
    status = getattr(LIB, f"rm_cheb_{name}")(
        *lead,
        _KINDS["S"](hc, len(c)),
        _KINDS["S"](hx, len(x)),
        _KINDS["M"](ho, len(result)),
        ctypes.byref(bad_index),
        ctypes.byref(detail),
    )
    for i, value in enumerate(ho):
        # A one-element slice is contiguous even when the whole buffer is strided.
        result[i : i + 1].cast("B")[:] = struct.pack(result.format, value)
    try:
        check(status, detail)
    except ChebError as error:
        if bad_index.value < len(x):
            error.index = bad_index.value
        # Match the public error class when the compiled Python backend is active.
        public_class = getattr(sys.modules["pyrmathcheb"], type(error).__name__)
        if isinstance(error, public_class):
            raise
        public_error = public_class(
            error.status,
            error.kind_name,
            error.name,
            error.reason,
            error.expected,
            error.found,
            error.index,
            error.expected_value,
            error.found_value,
        )
        raise public_error from None


def eval_series_batch(coeffs: object, xs: object, out: object) -> None:
    """Evaluate at each point; buffers hold doubles and out must be writable.

    Read-only input buffers and strided buffers are accepted. Each invalid point gets
    NaN. Other rows finish before the scalar error is raised, with its batch index.
    A length error leaves out unchanged.
    """
    _call("eval_series_batch", (), coeffs, xs, out)


def eval_series_on_batch(
    interval: tuple[float, float], coeffs: object, ts: object, out: object
) -> None:
    """Evaluate on interval, with the buffer and error rules of eval_series_batch."""
    _call("eval_series_on_batch", (_KINDS["I"](*interval),), coeffs, ts, out)


BATCH_FUNCTIONS = {
    "eval_series_batch": eval_series_batch,
    "eval_series_on_batch": eval_series_on_batch,
}
