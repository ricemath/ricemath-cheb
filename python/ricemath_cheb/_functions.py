# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from the table `PROTOTYPES`."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from ricemath_cheb._errors import check
from ricemath_cheb._native import LIB, PRECISIONS, PROTOTYPES, Detail

if TYPE_CHECKING:
    from collections.abc import Callable

_ANNOTATIONS = {
    "S": "Sequence[float]",
    "M": "MutableSequence[float]",
    "I": "tuple[float, float]",
    "V": "float",
    "N": "int",
}


def _make(name: str, suffix: str) -> Callable[..., float | None]:
    """Make the function `name`, with the suffix `_f32` for single precision."""
    scalar, kinds = PRECISIONS[suffix]
    params = PROTOTYPES[name]
    function = getattr(LIB, f"rm_cheb_{name}{suffix}")
    has_result = any(kind == "O" for _, kind in params)
    signature = inspect.Signature(
        [
            inspect.Parameter(
                pname, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=_ANNOTATIONS[kind]
            )
            for pname, kind in params
            if kind != "O"
        ],
        return_annotation="float" if has_result else "None",
    )

    def call(*args: object, **kwargs: object) -> float | None:
        given = signature.bind(*args, **kwargs).arguments
        holders: dict[str, ctypes.Array[ctypes.c_double]] = {}
        converted: list[object] = []
        result = scalar()
        for pname, kind in params:
            if kind in "SM":
                holders[pname] = (scalar * len(given[pname]))(*given[pname])
                converted.append(kinds[kind](holders[pname], len(holders[pname])))
            elif kind == "I":
                converted.append(kinds[kind](*given[pname]))
            elif kind == "O":
                converted.append(ctypes.byref(result))
            else:
                converted.append(given[pname])
        detail = Detail()
        check(function(*converted, ctypes.byref(detail)), detail)
        for pname, kind in params:
            if kind == "M":
                for index, value in enumerate(holders[pname]):
                    given[pname][index] = value
        return result.value if has_result else None

    call.__name__ = call.__qualname__ = f"{name}{suffix}"
    call.__doc__ = f"Call `rm_cheb_{name}{suffix}`. Output arrays are filled in place."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS = {f"{name}{suffix}": _make(name, suffix) for name in PROTOTYPES for suffix in PRECISIONS}
