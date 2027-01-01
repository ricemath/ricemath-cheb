# Copyright (c) 2026 Kevin J. Rice
"""Error classes: one per kind of the C library."""

from __future__ import annotations

import enum

from pyrmathcheb._native import LIB, Detail

_HAS_POSITION = 256
_NUMBER_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class Kind(enum.IntEnum):
    """The error kinds of the C library."""

    OK = 0
    INVALID_INPUT = 1
    TOO_LARGE = 2
    LENGTH_MISMATCH = 3
    SLICE_TOO_SHORT = 4
    EMPTY_SLICE = 5
    NO_CONVERGENCE = 6
    NULL_POINTER = 7
    PANIC = 8
    UNKNOWN_ERROR = 9


class ChebError(Exception):
    """Base class. The fields are those of the status code and of the detail struct."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Decode `status` and `detail`. A number field that `set` does not mark is None."""
        self.status = status
        self.kind = int(LIB.rm_cheb_error_kind(status))
        self.kind_name = LIB.rm_cheb_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= _HAS_POSITION else None
        for bit, field in _NUMBER_FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ChebError, ValueError):
    """Kind 1: an input value is not valid."""


class TooLargeError(ChebError, ValueError):
    """Kind 2: a length or order is too large."""


class LengthMismatchError(ChebError, ValueError):
    """Kind 3: two lengths must be equal and are not."""


class SliceTooShortError(ChebError, ValueError):
    """Kind 4: an array is shorter than the call needs."""


class EmptySliceError(ChebError, ValueError):
    """Kind 5: an array is empty."""


class NoConvergenceError(ChebError, ArithmeticError):
    """Kind 6: a numeric method did not converge."""


class NullPointerError(ChebError, ValueError):
    """Kind 7: a null pointer with a length above zero."""


class PanicError(ChebError):
    """Kind 8: the C library caught a panic."""


class UnknownError(ChebError):
    """Kind 9: an error that the C library cannot name."""


_CLASSES: dict[int, type[ChebError]] = {
    Kind.INVALID_INPUT: InvalidInputError,
    Kind.TOO_LARGE: TooLargeError,
    Kind.LENGTH_MISMATCH: LengthMismatchError,
    Kind.SLICE_TOO_SHORT: SliceTooShortError,
    Kind.EMPTY_SLICE: EmptySliceError,
    Kind.NO_CONVERGENCE: NoConvergenceError,
    Kind.NULL_POINTER: NullPointerError,
    Kind.PANIC: PanicError,
}


def check(code: int, detail: Detail) -> None:
    """Return when `code` is 0, else raise the class of its kind."""
    if code == 0:
        return
    raise _CLASSES.get(int(LIB.rm_cheb_error_kind(code)), UnknownError)(code, detail)
