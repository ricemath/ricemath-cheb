"""The test functions of the fixtures, in one text for every number type.

`value(name, t, exp, sin)` gives f(t); `derivative(name, t, exp, cos)` gives f'(t) (used only for
the scale of the sampling error). With mpmath numbers and mpmath.exp / mpmath.sin they give
route O
values; with numpy float64 or float32 scalars and numpy.exp / numpy.sin they are the straight float
values that set the tolerance factors. tests/common/mod.rs holds the same formulas in Rust
(`common::func`); keep the two texts equal. Every constant is exact in f32.
"""

from collections.abc import Callable
from typing import Protocol, Self, TypeVar


class Arithmetic(Protocol):
    """Define the scalar operations used by the fixture formulas."""

    def __add__(self, other: Self | float, /) -> Self:
        """Add a scalar or an exact constant."""
        ...

    def __radd__(self, other: float, /) -> Self:
        """Add the scalar to an exact constant."""
        ...

    def __sub__(self, other: Self | float, /) -> Self:
        """Subtract a scalar or an exact constant."""
        ...

    def __rsub__(self, other: float, /) -> Self:
        """Subtract from an exact constant."""
        ...

    def __mul__(self, other: Self | float, /) -> Self:
        """Multiply by a scalar or an exact constant."""
        ...

    def __rmul__(self, other: float, /) -> Self:
        """Multiply an exact constant by the scalar."""
        ...

    def __truediv__(self, other: Self | float, /) -> Self:
        """Divide by a scalar or an exact constant."""
        ...

    def __rtruediv__(self, other: float, /) -> Self:
        """Divide an exact constant by the scalar."""
        ...

    def __abs__(self) -> Self:
        """Return the absolute value in the scalar type."""
        ...


Scalar = TypeVar("Scalar", bound=Arithmetic)

NAMES = ["const3", "line", "poly5", "exp", "runge", "nearpole", "abs", "osc"]

# Where each function is sampled for coeffs.tsv and adaptive.tsv: (a, b) pairs.
INTERVALS = {
    "const3": [(-1.0, 1.0)],
    "line": [(-1.0, 1.0), (0.0, 4.0)],
    "poly5": [(-1.0, 1.0)],
    "exp": [(-1.0, 1.0), (0.0, 4.0)],
    "runge": [(-1.0, 1.0)],
    "nearpole": [(-1.0, 1.0)],
    "abs": [(-1.0, 1.0)],
    "osc": [(0.0, 2.0), (1000.0, 1001.0)],
}

POLE = 1.0625  # nearpole: 1 / (1.0625 - t), a pole just to the right of [-1, 1]


def value(
    name: str,
    t: Scalar,
    exp: Callable[[Scalar], Scalar],
    sin: Callable[[Scalar], Scalar],
) -> Scalar:
    """Compute the named value in the input scalar type."""
    if name == "const3":
        result = t * 0 + 3
    elif name == "line":
        result = 2 * t - 1
    elif name == "poly5":
        result = ((t * t - 2) * t * t + 0.5) * t  # t^5 - 2 t^3 + 0.5 t
    elif name == "exp":
        result = exp(t)
    elif name == "runge":
        result = 1 / (1 + 25 * t * t)
    elif name == "nearpole":
        result = 1 / (POLE - t)
    elif name == "abs":
        result = abs(t)
    elif name == "osc":
        result = sin(6 * t)
    else:
        raise ValueError(name)
    return result


def derivative(
    name: str,
    t: Scalar,
    exp: Callable[[Scalar], Scalar],
    cos: Callable[[Scalar], Scalar],
) -> Scalar:
    """Compute the named derivative in the input scalar type."""
    if name == "const3":
        result = t * 0
    elif name == "line":
        result = t * 0 + 2
    elif name == "poly5":
        result = (5 * t * t - 6) * t * t + 0.5
    elif name == "exp":
        result = exp(t)
    elif name == "runge":
        d = 1 + 25 * t * t
        result = -50 * t / (d * d)
    elif name == "nearpole":
        result = 1 / ((POLE - t) * (POLE - t))
    elif name == "abs":
        result = t * 0 + 1
    elif name == "osc":
        result = 6 * cos(6 * t)
    else:
        raise ValueError(name)
    return result
