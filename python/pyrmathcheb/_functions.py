# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from the table `PROTOTYPES`."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING, Any

from pyrmathcheb._errors import check
from pyrmathcheb._native import LIB, PRECISIONS, PROTOTYPES, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

_ANNOTATIONS = {
    "S": "Sequence[float]",
    "M": "MutableSequence[float]",
    "I": "tuple[float, float]",
    "V": "float",
    "N": "int",
}


def _convert(
    pname: str,
    kind: str,
    given: Mapping[str, Any],
    scalar: type[ctypes.c_double] | type[ctypes.c_float],
    holders: dict[str, ctypes.Array[Any]],
) -> object:
    """Convert one input argument. An array is copied to a C array kept in `holders`."""
    ctype = PRECISIONS["" if scalar is ctypes.c_double else "_f32"][1][kind]
    if kind in "SM":
        holders[pname] = (scalar * len(given[pname]))(*given[pname])
        return ctype(holders[pname], len(holders[pname]))
    if kind == "I":
        return ctype(*given[pname])
    return given[pname]


class _Catch:
    """A context manager that saves the first exception of its block and stops it."""

    def __init__(self) -> None:
        self.saved: BaseException | None = None

    def __enter__(self) -> None:
        return None

    def __exit__(self, _kind: object, error: BaseException | None, _trace: object) -> bool:
        if error is not None and self.saved is None:
            self.saved = error
        return error is not None


def _make(name: str, suffix: str) -> Callable[..., float | tuple[float, float] | None]:
    """Make the function `name`, with the suffix `_f32` for single precision."""
    scalar, _kinds = PRECISIONS[suffix]
    params = PROTOTYPES[name]
    function = getattr(LIB, f"rm_cheb_{name}{suffix}")
    has_result = any(kind == "O" for _, kind in params)
    has_count = any(kind == "C" for _, kind in params)
    signature = inspect.Signature(
        [
            inspect.Parameter(
                pname, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=_ANNOTATIONS[kind]
            )
            for pname, kind in params
            if kind not in "OC"
        ],
        return_annotation="int" if has_count else ("float" if has_result else "None"),
    )

    def call(*args: object, **kwargs: object) -> float | tuple[float, float] | None:
        given = signature.bind(*args, **kwargs).arguments
        holders: dict[str, ctypes.Array[ctypes.c_double]] = {}
        converted: list[object] = []
        result = scalar()
        uncertainty = scalar()
        count = ctypes.c_size_t()
        for pname, kind in params:
            if kind == "O":
                converted.append(ctypes.byref(uncertainty if pname == "out_std" else result))
            elif kind == "C":
                converted.append(ctypes.byref(count))
            else:
                converted.append(_convert(pname, kind, given, scalar, holders))
        detail = Detail()
        check(function(*converted, ctypes.byref(detail)), detail)
        for pname, kind in params:
            if kind == "M":
                for index, value in enumerate(holders[pname]):
                    given[pname][index] = value
        if has_count:
            return count.value
        if any(pname == "out_std" for pname, _ in params):
            return result.value, uncertainty.value
        return result.value if has_result else None

    call.__name__ = call.__qualname__ = f"{name}{suffix}"
    call.__doc__ = f"Call `rm_cheb_{name}{suffix}`. Output arrays are filled in place."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


#: Part 2 functions with plain arguments. Kind `C` is an output count, returned as an int.
_PART2 = {
    "values_to_coeffs": "values:S coeffs:M",
    "coeffs_to_values": "coeffs:S values:M",
    "values_first_to_coeffs": "values:S coeffs:M",
    "coeffs_to_values_first": "coeffs:S values:M",
    "barycentric_weights_first": "out:M",
    "barycentric_weights_second": "out:M",
    "barycentric_eval": "values:S x:V out:O",
    "barycentric_eval_first": "values:S x:V out:O",
    "roots": "interval:I coeffs:S out:M work:M count:C",
    "series_multiply_x": "coeffs:S out:M",
    "series_from_monomial": "a:S out:M",
    "series_to_monomial": "coeffs:S out:M work:M",
    "derivative_at": "interval:I coeffs:S t:V out:O",
    "derivative_n": "interval:I coeffs:S m:N out:M",
    "integral_between": "interval:I coeffs:S u:V v:V out:O",
    "clenshaw_curtis_weights": "out:M",
    "fejer_weights": "out:M",
    "values_to_coeffs_fast": "values:S coeffs:M work:M",
    "values_first_to_coeffs_fast": "values:S coeffs:M work:M",
    "coeffs_to_values_fast": "coeffs:S values:M work:M",
    "coeffs_to_values_first_fast": "coeffs:S values:M work:M",
    "values_to_coeffs_u": "values:S std_dev:S coeffs:M coeffs_std:M",
    "coeffs_to_values_u": "coeffs:S std_dev:S values:M values_std:M",
    "eval_series_u": "coeffs:S std_dev:S x:V out:O out_std:O",
    "amplitude_phase": "re:V re_std:V im:V im_std:V out:M",
    "fast_work_len": "n:N out:C",
}
#: Callback functions: the C arguments between `ctx` and `detail`.
_CALLBACKS = {
    "from_fn": "interval:I coeffs:M work:M",
    "from_fn_adaptive": "interval:I tol:V coeffs:M work:M len:C",
}


def _register() -> None:
    """Add the prototypes of part 2 to the table and set the C argument types."""
    for suffix, (scalar, kinds) in PRECISIONS.items():
        kinds["C"] = ctypes.POINTER(ctypes.c_size_t)
        callback = ctypes.CFUNCTYPE(scalar, scalar, ctypes.c_void_p)
        for name, spec in _PART2.items():
            PROTOTYPES[name] = tuple(tuple(part.split(":")) for part in spec.split())
            function = getattr(LIB, f"rm_cheb_{name}{suffix}")
            function.restype = ctypes.c_int32
            function.argtypes = [kinds[kind] for _, kind in PROTOTYPES[name]] + [
                ctypes.POINTER(Detail)
            ]
        for name, spec in _CALLBACKS.items():
            function = getattr(LIB, f"rm_cheb_{name}{suffix}")
            function.restype = ctypes.c_int32
            function.argtypes = [
                callback,
                ctypes.c_void_p,
                *(kinds[part.split(":")[1]] for part in spec.split()),
                ctypes.POINTER(Detail),
            ]


def _make_callback(name: str, suffix: str) -> Callable[..., int | None]:
    """Make `from_fn` or `from_fn_adaptive`: the first argument is a Python callable.

    An exception in the callable is saved, the wrapper returns NaN, and the same exception
    is raised after the C call.
    """
    scalar, kinds = PRECISIONS[suffix]
    params = [("f", "F"), *(tuple(part.split(":")) for part in _CALLBACKS[name].split())]
    function = getattr(LIB, f"rm_cheb_{name}{suffix}")
    callback_type = function.argtypes[0]
    annotations = {**_ANNOTATIONS, "F": "Callable[[float], float]"}
    signature = inspect.Signature(
        [
            inspect.Parameter(
                pname, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[kind]
            )
            for pname, kind in params
            if kind != "C"
        ],
        return_annotation="int" if name == "from_fn_adaptive" else "None",
    )

    def call(*args: object, **kwargs: object) -> int | None:
        given = signature.bind(*args, **kwargs).arguments
        saved = _Catch()

        def wrapper(t: float, _ctx: object) -> float:
            with saved:
                return float(given["f"](t))
            return float("nan")

        holders: dict[str, ctypes.Array[ctypes.c_double]] = {}
        count = ctypes.c_size_t()
        converted: list[object] = [callback_type(wrapper), None]
        for pname, kind in params[1:]:
            if kind == "M":
                holders[pname] = (scalar * len(given[pname]))(*given[pname])
                converted.append(kinds[kind](holders[pname], len(holders[pname])))
            elif kind == "I":
                converted.append(kinds[kind](*given[pname]))
            elif kind == "C":
                converted.append(ctypes.byref(count))
            else:
                converted.append(given[pname])
        detail = Detail()
        status = function(*converted, ctypes.byref(detail))
        for pname, holder in holders.items():
            given[pname][:] = holder
        if saved.saved is not None:
            raise saved.saved
        check(status, detail)
        return count.value if name == "from_fn_adaptive" else None

    call.__name__ = call.__qualname__ = f"{name}{suffix}"
    call.__doc__ = f"Call `rm_cheb_{name}{suffix}`. Output arrays are filled in place."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


_register()
FUNCTIONS = {f"{name}{suffix}": _make(name, suffix) for name in PROTOTYPES for suffix in PRECISIONS}
FUNCTIONS.update(
    {
        f"{name}{suffix}": _make_callback(name, suffix)
        for name in _CALLBACKS
        for suffix in PRECISIONS
    }
)


def _optional_uncertainty(name: str, suffix: str) -> Callable[..., Any]:
    """Add optional independent sample uncertainties to an existing call."""
    plain = FUNCTIONS[name + suffix]
    uncertain = FUNCTIONS[name + "_u" + suffix]

    def call(*args: object, std_dev: object = None, **kwargs: object) -> object:
        """Independent sample errors. With std_dev, return output standard uncertainties."""
        given = inspect.signature(call).bind(*args, **kwargs).arguments
        std_dev = given.pop("std_dev", std_dev)
        if std_dev is None:
            return plain(**given)
        values = given["coeffs" if name != "values_to_coeffs" else "values"]
        sigma = [std_dev] if isinstance(std_dev, (int, float)) else std_dev
        if name == "eval_series":
            return uncertain(values, sigma, given["x"])
        output = given["coeffs" if name == "values_to_coeffs" else "values"]
        std = [0.0] * len(output)
        uncertain(values, sigma, output, std)
        return std

    signature = inspect.signature(plain).replace(
        parameters=[
            *inspect.signature(plain).parameters.values(),
            inspect.Parameter("std_dev", inspect.Parameter.POSITIONAL_OR_KEYWORD, default=None),
        ]
    )
    call.__signature__ = signature  # type: ignore[attr-defined]
    call.__name__ = call.__qualname__ = name + suffix
    return call


for _suffix in PRECISIONS:
    for _name in ("values_to_coeffs", "coeffs_to_values", "eval_series"):
        FUNCTIONS[_name + _suffix] = _optional_uncertainty(_name, _suffix)
