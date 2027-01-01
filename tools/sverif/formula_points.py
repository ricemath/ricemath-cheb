"""Generate supplemental formula evidence from definitions, without calling Rust.

Run: python3 tools/sverif/formula_points.py > tests/sverif/generated/formula_points.tsv
O uses mpmath at 60 digits. X uses NumPy polynomial fitting and differentiation.
Point O uses sine; cosine is the second calculation, including singleton zero.
Inputs are rounded before either route. All scales exclude epsilon and k.
Transform and construction bounds are 16 eps scale sqrt(n), from C6.
Evaluation uses C7. Barycentric value and derivative bounds use 32 eps times
max(abs(samples)) times sum(abs(L_j)) or sum(abs(L_j')) respectively.
The derivative k=32 is the minimum in spec/bary_derivative.yaml. No bound
is chosen by measuring Rust. X is coarse; its independent check uses 1e-9
relative plus absolute error and does not set a Rust acceptance bound.
Singleton and basis cases supplement the fresh data; their exact zeros and
ones also occur in fixtures. They are not evidence of fresh-input uniqueness.
"""

from __future__ import annotations

import struct
from typing import TYPE_CHECKING, NamedTuple, TypeAlias

import mpmath as mp
import numpy as np
from numpy.polynomial import chebyshev as ch
from numpy.polynomial import polynomial as poly

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

    # The context factory creates subclasses of this real-number implementation.
    from mpmath.ctx_mp_python import _mpf

    OracleReal: TypeAlias = _mpf
    OracleValue: TypeAlias = _mpf | int | float


def rounded(value: float, precision: str) -> float:
    """Round an input before all reference calculations."""
    return (
        value if precision == "f64" else struct.unpack("f", struct.pack("f", value))[0]
    )


def nodes(n: int, *, first: bool) -> list[OracleReal]:
    """Compute the defining sine grid at oracle precision."""
    if n == 1:
        return [mp.mpf(0)]
    return [
        mp.sin(mp.pi * (2 * j + 1 - n) / (2 * n))
        if first
        else mp.sin(mp.pi * (2 * j - n + 1) / (2 * (n - 1)))
        for j in range(n)
    ]


def coefficients(values: list[OracleReal], *, first: bool) -> list[OracleReal]:
    """Apply the defining cosine inner products, including endpoint normalization."""
    n = len(values)
    if n == 1:
        return values.copy()
    result = []
    for k in range(n):
        if first:
            total = (
                sum(
                    v * mp.cos(mp.pi * k * (2 * j + 1) / (2 * n))
                    for j, v in enumerate(values)
                )
                * 2
                / n
            )
        else:
            total = (
                sum(
                    v
                    * mp.cos(mp.pi * k * j / (n - 1))
                    * (mp.mpf("0.5") if j in (0, n - 1) else 1)
                    for j, v in enumerate(values)
                )
                * 2
                / (n - 1)
            )
        total *= (-1) ** k
        if k == 0 or (not first and k == n - 1):
            total /= 2
        result.append(total)
    return result


def lagrange(
    grid: list[OracleReal], x: OracleReal
) -> tuple[list[OracleReal], list[OracleReal]]:
    """Compute Lagrange basis values and derivatives by products, without weights."""
    values, derivatives = [], []
    for j, node in enumerate(grid):
        others = [other for k, other in enumerate(grid) if k != j]
        denominator = mp.fprod(node - other for other in others)
        values.append(mp.fprod(x - other for other in others) / denominator)
        derivatives.append(
            sum(
                mp.fprod(x - other for k, other in enumerate(others) if k != omit)
                for omit in range(len(others))
            )
            / denominator
        )
    return values, derivatives


class Row(NamedTuple):
    """One typed record in the supplemental formula stream."""

    precision: str
    name: str
    n: int
    interval: tuple[float, float]
    x: float
    inputs: list[float]
    expected: Sequence[OracleValue]
    scales: Sequence[OracleValue]
    k: int
    auxiliary: str = "-"


def emit(row: Row) -> None:
    """Write one vector row from the independent reference calculations."""

    def digits(value: OracleValue) -> str:
        """Encode the independent result with 17 significant digits."""
        result = mp.nstr(value, 17, min_fixed=-30, max_fixed=30)
        assert isinstance(result, str)
        return result

    print(
        "\t".join(
            [
                row.precision,
                row.name,
                str(row.n),
                repr(row.interval[0]),
                repr(row.interval[1]),
                repr(row.x),
                ",".join(map(repr, row.inputs)),
                ",".join(map(digits, row.expected)),
                ",".join(map(digits, row.scales)),
                str(row.k),
                row.auxiliary,
            ]
        )
    )


def agree(oracle: Sequence[OracleValue], second: np.ndarray) -> None:
    """Check the independent coarse route; it never calls the implementation under test."""
    assert len(oracle) == len(second)
    assert np.allclose(list(map(float, oracle)), second, rtol=1e-9, atol=1e-9)


def generate(precision: str) -> None:
    """Generate constants, bases, mixed inputs and polynomial constructions."""
    unit = (-1.0, 1.0)
    for n in (1, 2, 6, 11):
        mixed = [
            rounded(((j * 37 + n * 11) % 113 - 53) / 128, precision) for j in range(n)
        ]
        cases = [[-0.578125] * n, [0.0] * (n - 1) + [0.7109375], mixed]
        for first in (False, True):
            grid = nodes(n, first=first)
            cosine = (
                np.zeros(1) if n == 1 else (ch.chebpts1(n) if first else ch.chebpts2(n))
            )
            agree(grid, cosine)
            emit(
                Row(
                    precision,
                    "chebyshev_points" + ("_first" if first else "_second"),
                    n,
                    unit,
                    0.0,
                    [],
                    grid,
                    [mp.mpf(1)] * n,
                    4,
                )
            )
            weights = [
                (-1) ** j * mp.cos(mp.pi * (2 * j + 1 - n) / (2 * n))
                if first
                else mp.mpf((-1) ** j)
                * (mp.mpf("0.5") if n > 1 and j in (0, n - 1) else 1)
                for j in range(n)
            ]
            # Product-derived weights have the same relative normalization and signs.
            raw = [
                1 / mp.fprod(node - other for i, other in enumerate(grid) if i != j)
                for j, node in enumerate(grid)
            ]
            agree(weights, np.array([float(v * weights[0] / raw[0]) for v in raw]))
            emit(
                Row(
                    precision,
                    "barycentric_weights" + ("_first" if first else "_second"),
                    n,
                    unit,
                    0.0,
                    [],
                    weights,
                    [mp.mpf(1)] * n,
                    4,
                )
            )
            for data in cases:
                transform_rows(precision, data, grid, first=first)
                query_rows(precision, data, grid, first=first)


def transform_rows(
    precision: str, data: list[float], grid: list[OracleReal], *, first: bool
) -> None:
    """Check and emit forward and backward transforms for one sample vector."""
    n, unit = len(data), (-1.0, 1.0)
    suffix = "_first" if first else ""
    values = list(map(mp.mpf, data))
    forward = coefficients(values, first=first)
    agree(forward, ch.chebfit(np.array(list(map(float, grid))), data, n - 1))
    scale = max(map(abs, values)) * mp.sqrt(n)
    emit(
        Row(
            precision,
            "values_first_to_coeffs" if first else "values_to_coeffs",
            n,
            unit,
            0.0,
            data,
            forward,
            [scale] * n,
            16,
        )
    )
    backward = [
        sum(c * mp.chebyt(j, node) for j, c in enumerate(values)) for node in grid
    ]
    agree(backward, ch.chebval(np.array(list(map(float, grid))), data))
    emit(
        Row(
            precision,
            "coeffs_to_values" + suffix,
            n,
            unit,
            0.0,
            data,
            backward,
            [sum(map(abs, values)) * mp.sqrt(n)] * n,
            16,
        )
    )


def query_rows(
    precision: str, data: list[float], grid: list[OracleReal], *, first: bool
) -> None:
    """Check and emit interpolation, derivative and series values at fresh queries."""
    n, unit = len(data), (-1.0, 1.0)
    suffix = "_first" if first else ""
    values = list(map(mp.mpf, data))
    for query in (-0.8125, 0.21875, 0.6875, *map(float, grid)):
        x = rounded(query, precision)
        basis, derivative = lagrange(grid, mp.mpf(x))
        power = poly.polyfit(np.array(list(map(float, grid))), data, n - 1)
        for name, factors, second in (
            ("barycentric_eval", basis, poly.polyval(x, power)),
            (
                "barycentric_derivative",
                derivative,
                poly.polyval(x, poly.polyder(power)),
            ),
        ):
            want = sum(v * factor for v, factor in zip(values, factors, strict=True))
            agree([want], np.array([second]))
            scale = max(map(abs, values)) * sum(map(abs, factors))
            emit(
                Row(
                    precision,
                    name + suffix,
                    n,
                    unit,
                    x,
                    data,
                    [want],
                    [scale],
                    32,
                )
            )
        if not first:
            want = sum(v * mp.chebyt(j, x) for j, v in enumerate(values))
            agree([want], np.array([ch.chebval(x, data)]))
            emit(
                Row(
                    precision,
                    "eval_series",
                    n,
                    unit,
                    x,
                    data,
                    [want],
                    [sum(map(abs, values))],
                    128 if precision == "f64" else 256,
                )
            )


def construction(precision: str) -> None:
    """Compute polynomial fixed and adaptive constructions from the C8 rule."""
    epsilon = mp.mpf(2) ** (-52 if precision == "f64" else -23)
    for a, b in ((-1.0, 1.0), (-2.0, 3.0), (4.0, 6.0)):
        mid, half = mp.mpf(a + b) / 2, mp.mpf(b - a) / 2
        for n in (1, 2, 7, 19):
            samples = [
                ((t * t) * t - t) + mp.mpf("0.375")
                for node in nodes(n, first=False)
                for t in (mid + half * node,)
            ]
            result = coefficients(samples, first=False)
            # Coordinate rounding contributes |t| sum j^2 |c_j| / half.
            scale = max(map(abs, samples)) + (abs(a) + abs(b)) / (b - a) * sum(
                j * j * abs(c) for j, c in enumerate(result)
            )
            emit(
                Row(
                    precision,
                    "from_fn",
                    n,
                    (a, b),
                    0.0,
                    [],
                    result,
                    [scale * mp.sqrt(n)] * n,
                    16,
                )
            )
        tol = rounded(2**-12, precision)
        previous = False
        for n in (17, 33, 65):
            samples = [
                ((t * t) * t - t) + mp.mpf("0.375")
                for node in nodes(n, first=False)
                for t in (mid + half * node,)
            ]
            result = coefficients(samples, first=False)
            threshold = max(map(abs, samples)) * max(tol, 8 * mp.sqrt(n) * epsilon)
            resolved = all(abs(c) <= threshold for c in result[n // 2 :])
            if previous and resolved:
                length = max(
                    (j + 1 for j, c in enumerate(result) if abs(c) > threshold),
                    default=1,
                )
                result = result[:length] + [mp.mpf(0)] * (65 - length)
                scale = max(map(abs, samples)) + (abs(a) + abs(b)) / (b - a) * sum(
                    j * j * abs(c) for j, c in enumerate(result)
                )
                emit(
                    Row(
                        precision,
                        "from_fn_adaptive",
                        65,
                        (a, b),
                        tol,
                        [],
                        result,
                        [scale * mp.sqrt(n)] * 65,
                        16,
                        str(length),
                    )
                )
                break
            previous = resolved
        else:
            message = "independent adaptive rule did not resolve"
            raise AssertionError(message)


def smooth_construction(precision: str) -> None:
    """Check nonpolynomial callbacks by 60-digit sums and NumPy fitting."""
    for a, b in ((-1.0, 1.0), (-2.0, 3.0), (4.0, 6.0)):
        mid, half = mp.mpf(a + b) / 2, mp.mpf(b - a) / 2
        for n in (1, 2, 7, 19):
            grid = nodes(n, first=False)
            samples = [mp.exp(mid + half * node) for node in grid]
            result = coefficients(samples, first=False)
            fitted = ch.chebfit(
                np.array(list(map(float, grid))),
                np.array(list(map(float, samples))),
                n - 1,
            )
            agree(result, fitted)
            scale = max(map(abs, samples)) + (abs(a) + abs(b)) / (b - a) * sum(
                j * j * abs(c) for j, c in enumerate(result)
            )
            emit(
                Row(
                    precision,
                    "from_fn",
                    n,
                    (a, b),
                    0.0,
                    [],
                    result,
                    [scale * mp.sqrt(n)] * n,
                    16,
                    "exp",
                )
            )


def main(
    generator: str,
    routes: str,
    bounds: str,
    writers: tuple[Callable[[str], None], ...],
) -> None:
    """Write shared version headers and run each independent route for both types."""
    mp.mp.dps = 60
    print(f"# {generator}; mpmath {mp.__version__}; numpy {np.__version__}; {routes}")
    print(f"# type fn n a b x input oracle scale k auxiliary; {bounds}")
    for precision in ("f64", "f32"):
        for writer in writers:
            writer(precision)


if __name__ == "__main__":
    main(
        "generator: tools/sverif/formula_points.py v2",
        "precision 60; O and X/S; f32 rounded first",
        "definitions in generator docstring",
        (generate, construction, smooth_construction),
    )
