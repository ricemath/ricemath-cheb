# Copyright (c) 2026 Kevin J. Rice
"""Shared checked selection of the existing numerical backends."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, Any

from pyrmathcheb._errors import check
from pyrmathcheb._native import LIB, PRECISIONS, PROTOTYPES, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator
    from typing import SupportsFloat


class _Ratio(ctypes.Structure):
    """Signed C ratio; Python Fraction has already reduced its components."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


class _Slice(ctypes.Structure):
    """C input ratio slice."""

    _fields_ = (("ptr", ctypes.POINTER(_Ratio)), ("len", ctypes.c_size_t))


class _Interval(ctypes.Structure):
    """C ratio interval."""

    _fields_ = (("a", _Ratio), ("b", _Ratio))


def _float(value: SupportsFloat, *, single: bool = False) -> float:
    """Convert without silent integer loss or finite single precision overflow."""
    if isinstance(value, bool):
        message = "bool is not a real number input"
        raise TypeError(message)
    rounded = float(value)
    if isinstance(value, int) and (not math.isfinite(rounded) or int(rounded) != value):
        message = "integer cannot be held exactly in float"
        raise ValueError(message)
    if isinstance(value, Fraction) and value.denominator == 1 and int(rounded) != value.numerator:
        message = "integer ratio cannot be held exactly in float"
        raise ValueError(message)
    if single and math.isfinite(rounded) and not math.isfinite(ctypes.c_float(rounded).value):
        message = "value is above the finite f32 range"
        raise OverflowError(message)
    return rounded


def _ratio(value: int | Fraction) -> _Ratio:
    """Check the signed 64 bit C representation before constructing it."""
    number = Fraction(value)
    if not -(2**63) <= number.numerator < 2**63 or not 0 < number.denominator < 2**63:
        message = "ratio components must fit signed 64 bit integers"
        raise OverflowError(message)
    _float(number)
    return _Ratio(number.numerator, number.denominator)


def _ratio_call(name: str, given: dict[str, Any]) -> object:
    """Call the generated C ratio entry with caller-owned conversion storage."""
    kinds = {**PRECISIONS[""][1], "S": _Slice, "V": _Ratio, "I": _Interval}
    function = getattr(LIB, f"rm_cheb_{name}_ratio")
    params = PROTOTYPES[name]
    arrays = any(kind == "S" for _, kind in params)
    function.restype = ctypes.c_int32
    function.argtypes = (
        [kinds[k] for _, k in params]
        + ([PRECISIONS[""][1]["M"]] if arrays else [])
        + [ctypes.POINTER(Detail)]
    )
    holders = {}
    arguments = []
    result = ctypes.c_double()
    for param, kind in params:
        if kind in "SM":
            scalar = _Ratio if kind == "S" else ctypes.c_double
            values = [_ratio(v) for v in given[param]] if kind == "S" else given[param]
            holder = (scalar * len(values))(*values)
            holders[param] = holder
            arguments.append(kinds[kind](holder, len(holder)))
        elif kind == "I":
            arguments.append(_Interval(*(_ratio(v) for v in given[param])))
        elif kind == "V":
            arguments.append(_ratio(given[param]))
        elif kind == "O":
            arguments.append(ctypes.byref(result))
        else:
            arguments.append(given[param])
    if arrays:
        count = max(len(given[p]) for p, k in params if k == "S")
        scratch = (ctypes.c_double * count)()
        arguments.append(PRECISIONS[""][1]["M"](scratch, count))
    detail = Detail()
    check(function(*arguments, ctypes.byref(detail)), detail)
    for param, kind in params:
        if kind == "M":
            given[param][:] = holders[param]
    return result.value if any(k == "O" for _, k in params) else None


def _inputs(given: dict[str, Any], inputs: tuple) -> Iterator[object]:
    """Read real inputs; output buffers and sizes do not select a form."""
    for param, kind in inputs:
        if param in given:
            value = given[param]
            yield from value if kind in "SIH" else (value,)


def _convert_inputs(real: dict, inputs: tuple, *, single: bool) -> dict:
    """Convert real inputs and keep references to in-place output storage."""
    inout = {param: real[param] for param, kind in inputs if kind == "H"}
    for param, kind in inputs:
        if param not in real:
            continue
        value = real[param]
        real[param] = (
            [_float(v, single=single) for v in value]
            if kind in "SIH"
            else _float(value, single=single)
        )
    return inout


def _wrap(namespace: dict, name: str, inputs: tuple, forms: tuple) -> Callable:
    """Keep the signature and backend while selecting checked number inputs."""
    plain = namespace[name]
    base = name.removesuffix("_f32")
    single_backend = namespace.get(name + "_f32")
    signature = inspect.signature(plain)
    position = 1 if base == "minimax_weighted" else 0

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        given = bound.arguments
        # The minimax binding keeps interval and output buffers in its variadic arguments.
        if name.startswith("minimax"):
            rest = given["args"]
            real = {"interval": rest[position]}
            if "tol" in given:
                real["tol"] = given["tol"]
        else:
            real = given
        values = tuple(_inputs(real, inputs))
        if any(isinstance(v, bool) for v in values):
            message = "bool is not a real number input"
            raise TypeError(message)
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", ())
        single = name.endswith("_f32") or (
            bool(values) and all(isinstance(v, float32) for v in values)
        )
        exact = any(isinstance(v, (int, Fraction)) for v in values)
        if not exact and not single:
            return plain(*args, **kwargs)
        if any(isinstance(v, Fraction) for v in values) and forms[1] == "-":
            message = f"{name} has no ratio form; see Number types in python/README.md"
            raise TypeError(message)
        all_exact = bool(values) and all(isinstance(v, (int, Fraction)) for v in values)
        if all_exact and forms[1] != "-" and name in PROTOTYPES and given.get("std_dev") is None:
            return _ratio_call(name, given)
        inout = _convert_inputs(real, inputs, single=single)
        if name.startswith("minimax"):
            rest = list(given["args"])
            rest[position] = real["interval"]
            given["args"] = tuple(rest)
            given.update({k: real[k] for k in ("tol",) if k in real})
        backend = single_backend if single and single_backend is not None else plain
        result = backend(*bound.args, **bound.kwargs)
        for param, output in inout.items():
            output[:] = real[param]
        return result

    return call
