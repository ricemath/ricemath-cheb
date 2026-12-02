"""Generate monomial fixtures from exact rational basis matrices, without crate code."""

import argparse
import math
import platform
from fractions import Fraction
from pathlib import Path

import numpy as np
from numpy.polynomial import chebyshev as cheb

OPS = ("series_multiply_x", "series_from_monomial", "series_to_monomial")
MIRRORS = (cheb.chebmulx, cheb.poly2cheb, cheb.cheb2poly)


def matrix(op: int, n: int) -> list[list[Fraction]]:
    """Derive columns from the closed forms of powers and Chebyshev polynomials."""
    rows = [[Fraction(0) for _ in range(n)] for _ in range(n + (op == 0))]
    for j in range(n):
        if op == 0:
            rows[j + 1][j] = Fraction(1, 1 if j == 0 else 2)
            if j:
                rows[j - 1][j] = Fraction(1, 2)
        elif j == 0:
            rows[0][j] = Fraction(1)
        else:
            for m in range(j // 2 + 1):
                k = j - 2 * m
                if op == 1:
                    rows[k][j] = Fraction(math.comb(j, m), 2 ** (j - 1 + (k == 0)))
                else:
                    rows[k][j] = Fraction(j * math.comb(j - m, m), 2 * (j - m)) * (
                        (-1) ** m * 2**k
                    )
    return rows


def vector(values: list[float]) -> str:
    """Keep round-trip decimal representations, including signed zeros."""
    return ",".join(repr(float(x)) for x in values)


def generate(dtype: type, date: str) -> None:
    """Write exact values, condition units, mirror bounds and independent numpy values."""
    rng = np.random.default_rng(65053)
    lines = [
        f"# gen_monomial.py v1; Python {platform.python_version()}; numpy {np.__version__}; {date}",
        "# O: Fraction exact; unit=eps*abs(matrix)*abs(input); k=power of two >=16, >=4*mirror error/unit",
        "# function input oracle unit k numpy_float64; error rows: function error kind variant name",
    ]
    for op, (name, mirror) in enumerate(zip(OPS, MIRRORS, strict=True)):
        sets = [[rng.uniform(-1, 1) for _ in range(n)] for n in (1, 2, 3, 5, 9, 16, 24)]
        sets += [[0.0] * k + [1.0] for k in (4, 20)]
        for values in sets:
            a = [float(dtype(x)) for x in values]
            exact = [Fraction(x) for x in a]
            mat = matrix(op, len(a))
            oracle = [
                sum((c * x for c, x in zip(row, exact, strict=True)), Fraction())
                for row in mat
            ]
            units = [
                sum((abs(c * x) for c, x in zip(row, exact, strict=True)), Fraction())
                * Fraction(float(np.finfo(dtype).eps))
                for row in mat
            ]
            straight = list(mirror(np.array(a, dtype=dtype)))
            coarse = list(mirror(np.array(a, dtype=np.float64)))
            straight += [0.0] * (len(mat) - len(straight))
            coarse += [0.0] * (len(mat) - len(coarse))
            error = max(
                (
                    float(abs(Fraction(float(x)) - y) / u) if u else 0.0
                    for x, y, u in zip(straight, oracle, units, strict=True)
                ),
                default=0.0,
            )
            k = 16
            while k < 4 * error:
                k *= 2
            lines.append(
                "\t".join(
                    (
                        name,
                        vector(a),
                        vector(oracle),
                        vector(units),
                        str(k),
                        vector(coarse),
                    )
                )
            )
        for kind, variant, arg in (
            ("empty", "EmptySlice", "a" if op == 1 else "coeffs"),
            ("nan", "InvalidInput", "a" if op == 1 else "coeffs"),
        ):
            lines.append(f"{name}\terror\t{kind}\t{variant}\t{arg}")
    suffix = "_f32" if dtype is np.float32 else ""
    path = (
        Path(__file__).resolve().parents[2] / "tests" / "data" / f"monomial{suffix}.tsv"
    )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both float formats with a required reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype in (np.float64, np.float32):
        generate(dtype, args.date)


if __name__ == "__main__":
    main()
