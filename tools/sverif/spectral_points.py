"""Generate spectral O/X/S evidence without importing the library under test.

Run: python3 tools/sverif/spectral_points.py > tests/sverif/generated/spectral_points.tsv
O: mpmath at 60 digits, applied to inputs rounded before either calculation.
X: NumPy eigenvalues and Chebyshev roots, each matched once at coarse 1e-9.
S: trace/determinant identities and exact rational polynomial factors.
Eigen bounds use 16*n*eps*norm_F(H)*cond, the generator's minimum k.
Root bounds use 64*eps*(half*(sum(abs(c))/abs(p'(r))+1)+abs(mid)+half),
the original root fixture rule and its minimum k. Neither bound uses Rust errors.
"""

from __future__ import annotations

from fractions import Fraction

import mpmath as mp
import numpy as np
from formula_points import Row, emit, rounded
from numpy.polynomial import chebyshev as ch


def match(oracle: list[complex], second: list[complex]) -> None:
    """Match each eigenvalue to one unused second-route value."""
    assert len(oracle) == len(second)
    remaining = second.copy()
    for value in oracle:
        nearest = min(range(len(remaining)), key=lambda j: abs(remaining[j] - value))
        assert abs(remaining.pop(nearest) - value) <= 1e-9 * (1 + abs(value))


def eigen_rows(precision: str) -> None:
    """Use nonnormal, split, triangular, and real/complex-pair matrices."""
    cases = [
        [[-0.6875]],
        [[0.375, -0.8125], [0.8125, 0.375]],
        [[-0.375, 0.625], [0.125, 0.9375]],
        [[-0.6875, 0.3125, -0.15625], [0, 0.21875, 0.4375], [0, 0, 0.84375]],
    ]
    for n in (3, 5, 7):
        for split in (False, True):
            h = [[0.0] * n for _ in range(n)]
            for i in range(n):
                for j in range(max(0, i - 1), n):
                    h[i][j] = ((i * 31 + j * 47 + n * 13) % 61 - 29) / 32
            if split:
                h[n // 2][n // 2 - 1] = 0.0
            cases.append(h)
    for h in cases:
        data = [rounded(v, precision) for row in h for v in row]
        n = len(h)
        matrix = mp.matrix([data[i * n : (i + 1) * n] for i in range(n)])
        ev, left, right = mp.eig(matrix, left=True, right=True)
        match(list(map(complex, ev)), list(np.linalg.eigvals(np.array(h))))
        norm = mp.sqrt(sum(v * v for v in data))
        scales, expected = [], []
        for i in sorted(range(n), key=lambda j: (mp.re(ev[j]), mp.im(ev[j]))):
            nl = mp.sqrt(sum(abs(left[i, j]) ** 2 for j in range(n)))
            nr = mp.sqrt(sum(abs(right[j, i]) ** 2 for j in range(n)))
            dot = sum(left[i, j] * right[j, i] for j in range(n))
            scales.extend([norm * nl * nr / abs(dot)] * 2)
            expected.extend([mp.re(ev[i]), mp.im(ev[i])])
        trace = sum(matrix[i, i] for i in range(n))
        determinant = mp.det(matrix)
        assert abs(sum(ev) - trace) <= mp.mpf("1e-45") * (1 + abs(trace))
        assert abs(mp.fprod(ev) - determinant) <= mp.mpf("1e-45") * (
            1 + abs(determinant)
        )
        emit(
            Row(
                precision,
                "hessenberg_eigenvalues",
                n,
                (-1.0, 1.0),
                0.0,
                data,
                expected,
                scales,
                16 * n,
                f"{float(trace)},{float(determinant)}",
            )
        )


def root_rows(precision: str) -> None:
    """Make exact rational polynomials, exterior/complex factors and T_n series."""
    f = Fraction
    factors = [
        [[f(13, 16), f(1)], [f(5, 32), f(1)], [f(-9, 16), f(1)]],
        [[f(7, 16), f(1)], [f(-7, 16), f(1)], [f(-225, 512), f(1)]],
        [[f(3, 16), f(1)], [f(-21, 16), f(1)], [f(9, 64), f(0), f(1)]],
    ]
    cases = []
    for parts in factors:
        power = [f(1)]
        for factor in parts:
            product = [f(0)] * (len(power) + len(factor) - 1)
            for i, value in enumerate(power):
                for j, other in enumerate(factor):
                    product[i + j] += value * other
            power = product
        c = [
            rounded(float(v), precision) for v in ch.poly2cheb(list(map(float, power)))
        ]
        # These small dyadic coefficients remain exact in both supported types.
        assert [f(float(v)) for v in ch.cheb2poly(c)] == power
        oracle = mp.polyroots(
            list(map(float, reversed(power))), maxsteps=500, error=False
        )
        cases.append(
            (
                c,
                sorted(
                    mp.re(r)
                    for r in oracle
                    if abs(mp.im(r)) < mp.mpf("1e-45") and -1 <= mp.re(r) <= 1
                ),
            )
        )
    for n in (7, 13):
        c = [0.0] * n + [1.0]
        oracle = sorted(mp.cos(mp.pi * (2 * j + 1) / (2 * n)) for j in range(n))
        cases.append((c, oracle))
    for c, oracle in cases:
        second = [
            complex(v)
            for v in ch.chebroots(c)
            if abs(complex(v).imag) < 1e-9 and -1 <= complex(v).real <= 1
        ]
        match(list(map(complex, oracle)), second)
        for a, b in ((-1.0, 1.0), (-3.0, 2.0), (1000.0, 1001.0)):
            mid, half = mp.mpf(a + b) / 2, mp.mpf(b - a) / 2
            scales = []
            for r in oracle:
                derivative = mp.diff(
                    lambda t, coeffs=c: sum(
                        mp.mpf(v) * mp.chebyt(j, t) for j, v in enumerate(coeffs)
                    ),
                    r,
                )
                condition = sum(map(abs, c)) / abs(derivative) + 1
                scales.append(half * condition + abs(mid) + half)
            emit(
                Row(
                    precision,
                    "roots",
                    len(c) - 1,
                    (a, b),
                    0.0,
                    c,
                    [mid + half * r for r in oracle],
                    scales,
                    64,
                )
            )


def main() -> None:
    """Write all source versions and independent-route details in the header."""
    mp.mp.dps = 60
    print(
        f"# tools/sverif/spectral_points.py v1; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; Fraction exact rationals; 60 digits; O/X/S; rounded inputs"
    )
    print(
        "# type fn n a b x input oracle scale k auxiliary; bounds in generator docstring"
    )
    for precision in ("f64", "f32"):
        eigen_rows(precision)
        root_rows(precision)


if __name__ == "__main__":
    main()
