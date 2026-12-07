# Copyright (c) 2026 Kevin J. Rice
"""Python binding of the ricemath_cheb C library, with ctypes. Standard library only."""

from pyrmcheb._errors import (
    ChebError,
    EmptySliceError,
    InvalidInputError,
    Kind,
    LengthMismatchError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    SliceTooShortError,
    TooLargeError,
    UnknownError,
)
from pyrmcheb._functions import FUNCTIONS
from pyrmcheb._native import LIB, LibraryNotFoundError

globals().update(FUNCTIONS)
__version__ = LIB.rm_cheb_version().decode()
__all__ = [
    "ChebError",
    "EmptySliceError",
    "InvalidInputError",
    "Kind",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "SliceTooShortError",
    "TooLargeError",
    "UnknownError",
]
__all__ += list(FUNCTIONS)
