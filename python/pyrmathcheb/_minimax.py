# Copyright (c) 2026 Kevin J. Rice
"""The best polynomial approximation (Remez method).

Functions: `minimax`, `minimax_weighted`, `minimax_work_len`.
"""

from __future__ import annotations

import ctypes
import logging
from typing import TYPE_CHECKING, Any, NamedTuple, cast

from pyrmathcheb._errors import check
from pyrmathcheb._native import LIB, PRECISIONS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, MutableSequence, Sequence


logger = logging.getLogger(__name__)
logger.addHandler(logging.NullHandler())  # the saved error is re-raised; no stderr output


class Minimax(NamedTuple):
    """The result of a minimax call.

    Holds errors, number of solves and stop reason (0 converged, 1 rounding limit).
    """

    levelled_error: float
    max_error: float
    iterations: int
    status: int


class _Catch:
    """Saves the first exception of a callback and stops it at the C boundary."""

    def __init__(self) -> None:
        self.saved: Exception | None = None

    def run(self, f: Callable[[float], float], t: float) -> float:
        """Call `f(t)`. On an exception, save it and return NaN."""
        try:
            return float(f(t))
        except Exception as error:  # a callback error must not cross the C call
            logger.exception("minimax callback raised")
            if self.saved is None:
                self.saved = error
            return float("nan")


def _result_type(scalar: type) -> type[ctypes.Structure]:
    class Result(ctypes.Structure):
        """Mirror of `rm_cheb_minimax`."""

        _fields_ = (
            ("levelled_error", scalar),
            ("max_error", scalar),
            ("iterations", ctypes.c_size_t),
            ("status", ctypes.c_int32),
        )

    return Result


def _make_work_len() -> Callable[[int], int]:
    function = LIB.rm_cheb_minimax_work_len
    function.restype = ctypes.c_int32
    function.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(Detail)]

    def minimax_work_len(degree: int) -> int:
        """Return the length of `work` for `degree` (0 to 50): `7 (degree + 2) + 2`."""
        out = ctypes.c_size_t()
        detail = Detail()
        status = function(degree, ctypes.byref(out), ctypes.byref(detail))
        check(status, detail)
        return out.value

    return minimax_work_len


def _make(suffix: str, *, weighted: bool) -> Callable[..., Minimax]:
    scalar, kinds = PRECISIONS[suffix]
    callback = ctypes.CFUNCTYPE(scalar, scalar, ctypes.c_void_p)
    result_type = _result_type(scalar)
    name = ("minimax_weighted" if weighted else "minimax") + suffix
    function = getattr(LIB, f"rm_cheb_{name}")
    function.restype = ctypes.c_int32
    head = [callback, ctypes.c_void_p] + ([callback, ctypes.c_void_p] if weighted else [])
    function.argtypes = [
        *head,
        kinds["I"],
        scalar,
        ctypes.c_size_t,
        kinds["M"],
        kinds["M"],
        ctypes.POINTER(result_type),
        ctypes.POINTER(Detail),
    ]

    def call(
        f: Callable[[float], float],
        *args: Callable[[float], float] | Sequence[float] | tuple[float, float],
        tol: float = 1e-3,
        max_iter: int = 60,
    ) -> Minimax:
        saved = _Catch()
        w: Callable[[float], float] | None = None
        if weighted:
            w = cast("Callable[[float], float]", args[0])
            rest = args[1:]
        else:
            rest = args
        interval = cast("tuple[float, float]", rest[0])
        coeffs = cast("MutableSequence[float]", rest[1])
        work = cast("MutableSequence[float]", rest[2])
        cf = callback(lambda t, _c: saved.run(f, t))
        cw = callback(lambda t, _c: saved.run(w, t)) if w is not None else None
        hc = (scalar * len(coeffs))(*coeffs)
        hw = (scalar * len(work))(*work)
        result = result_type()
        detail = Detail()
        lead = (cf, None, cw, None) if weighted else (cf, None)
        status = function(
            *lead,
            kinds["I"](*interval),
            tol,
            max_iter,
            kinds["M"](hc, len(hc)),
            kinds["M"](hw, len(hw)),
            ctypes.byref(result),
            ctypes.byref(detail),
        )
        if saved.saved is not None:
            raise saved.saved
        check(status, detail)
        coeffs[:] = hc
        work[:] = hw
        return Minimax(result.levelled_error, result.max_error, result.iterations, result.status)

    call.__name__ = call.__qualname__ = name
    call.__doc__ = (
        f"Call `rm_cheb_{name}`. `coeffs` (degree + 1 values) and `work` are filled in place."
    )
    return call


def _build() -> dict[str, Callable[..., Any]]:
    functions: dict[str, Callable[..., Any]] = {"minimax_work_len": _make_work_len()}
    for suffix in PRECISIONS:
        functions[f"minimax{suffix}"] = _make(suffix, weighted=False)
        functions[f"minimax_weighted{suffix}"] = _make(suffix, weighted=True)
    return functions


MINIMAX_FUNCTIONS = _build()
