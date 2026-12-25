# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and describe its functions for ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

LIB_ENV = "RICEMATH_CHEB_LIB"
FIELD_BYTES = 32
REASON_BYTES = 128


class LibraryNotFoundError(OSError):
    """The C library file is in none of the four places that `load` looks at."""


class Detail(ctypes.Structure):
    """Mirror of `rm_cheb_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * FIELD_BYTES),
        ("reason", ctypes.c_char * REASON_BYTES),
    )


def _structs(scalar: type) -> dict[str, object]:
    """Return the ctypes argument types of one precision, by argument kind."""

    class Slice(ctypes.Structure):
        """Mirror of `rm_cheb_slice` and `rm_cheb_slice_mut`."""

        _fields_ = (("ptr", ctypes.POINTER(scalar)), ("len", ctypes.c_size_t))

    class Interval(ctypes.Structure):
        """Mirror of `rm_cheb_interval`."""

        _fields_ = (("a", scalar), ("b", scalar))

    return {
        "S": Slice,
        "M": Slice,
        "I": Interval,
        "V": scalar,
        "O": ctypes.POINTER(scalar),
        "N": ctypes.c_size_t,
    }


#: Per name suffix: the C scalar type and the argument types by kind.
PRECISIONS = {
    "": (ctypes.c_double, _structs(ctypes.c_double)),
    "_f32": (ctypes.c_float, _structs(ctypes.c_float)),
}

# Kinds: S input array, M output array, V value, O output value, I interval, N size.
# Every function ends with `detail`. Names are in the export order of `capi/src/lib.rs`.
_SPEC = {
    "chebyshev_points_first": "out:M",
    "chebyshev_points_second": "out:M",
    "eval_series": "coeffs:S x:V out:O",
    "eval_series_on": "interval:I coeffs:S t:V out:O",
    "derivative": "interval:I coeffs:S out:M",
    "integral": "interval:I coeffs:S out:M",
    "definite_integral": "interval:I coeffs:S out:O",
    "series_add": "a:S b:S out:M",
    "series_multiply": "a:S b:S out:M",
    "hessenberg_eigenvalues": "h:M n:N re:M im:M",
}
PROTOTYPES = {
    name: tuple(tuple(part.split(":")) for part in spec.split()) for name, spec in _SPEC.items()
}

#: The functions without a twin: result type and argument types.
FIXED = {
    "rm_cheb_error_kind": (ctypes.c_int32, (ctypes.c_int32,)),
    "rm_cheb_error_kind_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "rm_cheb_status_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "rm_cheb_version": (ctypes.c_char_p, ()),
}


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_cheb_capi.dll"
    extension = ".dylib" if sys.platform == "darwin" else ".so"
    return f"libricemath_cheb_capi{extension}"


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin:
        return None
    return Path(spec.origin)


def load() -> ctypes.CDLL:
    """Find the C library, load it and set the prototypes of its functions.

    The order is: the file named by `RICEMATH_CHEB_LIB`, then `_lib/` next to this
    module (an installed wheel), then `target/release/` of the source checkout, then the
    file of the pyo3 module, which holds the C functions (a build from a source package).
    """
    here = Path(__file__).resolve().parent
    name = library_name()
    bundled = here / "_lib" / name
    default = here.parents[1] / "target" / "release" / name
    module = module_file()
    chosen = os.environ.get(LIB_ENV)
    if chosen:
        path = Path(chosen)
    elif bundled.is_file():
        path = bundled
    elif default.is_file() or module is None:
        path = default
    else:
        path = module
    if not path.is_file():
        message = (
            f"C library not found: tried {LIB_ENV}={chosen!r}, {bundled}, {default} "
            f"and the pyo3 module file {module}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path))
    for name, (result, arguments) in FIXED.items():
        function = getattr(lib, name)
        function.restype = result
        function.argtypes = list(arguments)
    for name, params in PROTOTYPES.items():
        for suffix, (_, kinds) in PRECISIONS.items():
            function = getattr(lib, f"rm_cheb_{name}{suffix}")
            function.restype = ctypes.c_int32
            function.argtypes = [kinds[kind] for _, kind in params] + [ctypes.POINTER(Detail)]
    return lib


LIB = load()
