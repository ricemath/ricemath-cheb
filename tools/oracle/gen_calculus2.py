"""Generate calculus extension rows from exact rational definitions."""

import argparse
import datetime
import platform
from fractions import Fraction as F
from pathlib import Path

import numpy as np
from numpy.polynomial import chebyshev as ch


def differentiate(c: list[F], half: F) -> list[F]:
    """Sum the coefficients of k U_(k-1), independently of the C9 recurrence."""
    return [sum((F(k * (1 if j == 0 else 2)) * c[k] / half
                 for k in range(j + 1, len(c), 2)), F(0)) for j in range(len(c))]


def evaluate(c: list[F], x: F) -> F:
    """Evaluate by forward Chebyshev polynomials in exact arithmetic."""
    previous, current, result = F(1), x, c[0]
    for k in range(1, len(c)):
        result += c[k] * current
        previous, current = current, 2 * x * current - previous
    return result


def rows(dtype: type[np.float32] | type[np.float64]) -> list[str]:
    """Return oracle and numpy values with independently measured bounds."""
    result = []
    for i in range(15):
        n = (1, 2, 3, 7, 16, 30)[i % 6]
        a, b = map(F, ((-1, 1), (0, 4), (1000, 1001))[i % 3])
        half, mid = (b - a) / 2, (a + b) / 2
        c = [F(float(dtype(((k * 7 + i) % 19 - 9) / 17))) for k in range(n)]
        u = F(float(dtype(float(mid + half * (F(-1), F(1), F(1, 3))[i % 3]))))
        v = F(float(dtype(float(mid + half * (F(1), F(-1, 3), F(1, 3))[i % 3]))))
        x, y = (u - mid) / half, (v - mid) / half
        m = (0, 1, 2, n)[i % 4]
        d = differentiate(c, half)
        dm = c
        for _ in range(min(m, n)):
            dm = differentiate(dm, half)
        primitive = [F(0)] + [(c[k - 1] * (2 if k == 1 else 1)
                      - (c[k + 1] if k + 1 < n else 0)) / (2 * k) for k in range(1, n + 1)]
        nc = np.array(list(map(float, c)), dtype=dtype)
        nx, ny = dtype((dtype(float(u)) - dtype(float(mid))) / dtype(float(half))), dtype(float(y))
        nd = ch.chebder(nc, scl=dtype(1 / float(half)))
        ni = ch.chebint(nc, scl=dtype(float(half)))
        eps = F(float(np.finfo(dtype).eps))
        scale = sum(map(abs, c))
        dscale = sum((k * k * abs(c[k]) for k in range(n)), F(0)) / half
        map_term = abs(evaluate(differentiate(d, half), x)) * (abs(u) + abs(mid) + half)
        cases = [("derivative_at", [evaluate(d, x)], [ch.chebval(nx, nd)], eps * (dscale + map_term)),
                 ("derivative_n", dm, ch.chebder(nc, m=m, scl=dtype(1 / float(half))),
                  eps * max(scale, sum(map(abs, dm)))),
                 ("integral_between", [half * (evaluate(primitive, y) - evaluate(primitive, x))],
                  [ch.chebval(ny, ni) - ch.chebval(nx, ni)], eps * half * scale)]
        for op, exact, mirror, unit in cases:
            values = list(map(float, mirror))
            values += [0.0] * (len(exact) - len(values))
            unit = float(unit) or float(eps)
            error = max(abs(float(o) - z) / unit for o, z in zip(exact, values, strict=True))
            bound = 16
            while bound < 4 * error:
                bound *= 2
            fields = [op, str(float(a)), str(float(b)), ",".join(map(str, map(float, c))),
                      str(float(u)), str(float(v)), str(m), ",".join(map(str, map(float, exact))),
                      ",".join(map(str, values)), str(unit), str(bound)]
            result.append("\t".join(fields))
    return result


def main() -> None:
    """Write both files with a reproducible date and provenance header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=datetime.date.fromisoformat, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        header = (f"# generator: tools/oracle/gen_calculus2.py 1.0; Python {platform.python_version()}; "
                  f"numpy {np.__version__}; date {args.date}; precision: exact Fractions\n"
                  "# O: exact rational definitions; X: numpy chebder/chebval/chebint; inputs rounded to type\n"
                  "# unit: eps*sum(k^2|c_k|)/half plus C7 map term for point derivative; "
                  "eps*max(sum|c|,sum|d_m|) for order m; eps*half*sum|c| for integral\n"
                  "# bound: k is a power of two >= 4 times numpy error/unit, at least 16\n"
                  "# op a b coeffs u v m oracle numpy unit k (tab separated)\n")
        (root / f"calculus2{suffix}.tsv").write_text(header + "\n".join(rows(dtype)) + "\n")


if __name__ == "__main__":
    main()
