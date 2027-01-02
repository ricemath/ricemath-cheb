# Copyright (c) 2026 Kevin J. Rice
"""Python binding of the ricemath_cheb library.

The package uses the compiled module `pyrmathcheb._native_pyo3` when it is present. Else it uses
the ctypes layer over the C library. The public names, error classes and messages are the same.
"""

from pyrmathcheb import _errors
from pyrmathcheb._batch import BATCH_FUNCTIONS as BATCH_FUNCTIONS
from pyrmathcheb._batch import eval_series_batch, eval_series_on_batch
from pyrmathcheb._errors import Kind
from pyrmathcheb._functions import FUNCTIONS
from pyrmathcheb._minimax import MINIMAX_FUNCTIONS, Minimax
from pyrmathcheb._native import LIB, LibraryNotFoundError
from pyrmathcheb._number_forms import _install

_CLASS_NAMES = (
    "ChebError",
    "EmptySliceError",
    "InvalidInputError",
    "LengthMismatchError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "SliceTooShortError",
    "TooLargeError",
    "UnknownError",
)

try:
    from pyrmathcheb import _native_pyo3

    _BACKEND = _native_pyo3
except ImportError:
    _BACKEND = None

if _BACKEND is None:
    _BACKEND_NAME = "pyrmathcheb._native"
    globals().update({name: getattr(_errors, name) for name in _CLASS_NAMES})
    globals().update(FUNCTIONS)
else:
    _BACKEND_NAME = _BACKEND.__name__
    globals().update({name: getattr(_BACKEND, name) for name in _CLASS_NAMES})
    globals().update({name: getattr(_BACKEND, name) for name in FUNCTIONS})
globals().update(MINIMAX_FUNCTIONS)

__version__ = LIB.rm_cheb_version().decode()
__all__ = list(_CLASS_NAMES)
__all__ += ["Kind", "LibraryNotFoundError", "Minimax"]
__all__.sort()
__all__ += list(FUNCTIONS) + list(MINIMAX_FUNCTIONS)
__all__ += ["eval_series_batch", "eval_series_on_batch"]

_install(globals())
