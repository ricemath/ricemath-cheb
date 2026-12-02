"""Generate derivative data from cosine coefficients at 60 decimal digits."""

from __future__ import annotations

import argparse
import datetime as dt
import platform
import runpy
from pathlib import Path

import mpmath as mp
import numpy as np


def coefficients(y: list[mp.mpf], first: int) -> list[mp.mpf]:
    """Compute coefficients by cosine sums, independently of barycentric sums."""
    n = len(y)
    if n == 1:
        return y[:]
    angles = [mp.pi * (1 - (2*j+1)/(2*mp.mpf(n))) if first
              else mp.pi * (1-j/mp.mpf(n-1)) for j in range(n)]
    c = [2 * sum(v * mp.cos(k*t) * (mp.mpf("0.5") if not first and j in (0, n-1)
                 else 1) for j, (v, t) in enumerate(zip(y, angles, strict=True)))
         / (n if first else n-1) for k in range(n)]
    c[0] /= 2
    if not first:
        c[-1] /= 2
    return c


def series_derivative(c: list[mp.mpf], x: mp.mpf) -> mp.mpf:
    """Evaluate sum k c_k U_(k-1)(x) by the polynomial recurrence."""
    previous, current, result = mp.mpf(0), mp.mpf(1), mp.mpf(0)
    for k in range(1, len(c)):
        result += k*c[k]*current
        previous, current = current, 2*x*current-previous
    return result


def mirror(p: np.ndarray, y: np.ndarray, x: np.floating, first: int) -> float:
    """Compute the stated barycentric formulas in the target float type."""
    scalar, n = p.dtype.type, len(p)
    w = [scalar((-1)**j) * (np.sin(scalar(np.pi)*scalar(2*j+1)/scalar(2*n))
         if first else scalar(0.5 if n > 1 and j in (0, n-1) else 1)) for j in range(n)]
    if x in p:
        k = list(p).index(x)
        return float(sum((w[j]/w[k])*(y[j]-y[k])/(x-p[j])
                         for j in range(n) if j != k))
    terms = [w[j]/(x-p[j]) for j in range(n)]
    denominator = sum(terms)
    value = sum(t*v for t, v in zip(terms, y, strict=True))/denominator
    return float(sum(t*(value-v)/(x-node) for t, v, node in zip(terms, y, p, strict=True))
                 / denominator)


def row(name: str, n: int, first: int, dtype: type) -> str:
    """Make one row with sample values and node and off-node queries."""
    nodes = [mp.mpf(0) if n == 1 else -mp.cos(mp.pi*(2*j+1)/(2*n)) if first
             else -mp.cos(mp.pi*j/(n-1)) for j in range(n)]
    p = np.array([float(t) for t in nodes], dtype=dtype)
    function = runpy.run_path(str(Path(__file__).with_name("funcs.py")))["value"]
    y = np.array([float(function(name, mp.mpf(float(t)), mp.exp, mp.sin)) for t in p],
                 dtype=dtype)
    samples = [mp.mpf(float(v)) for v in y]
    c = coefficients(samples, first)
    basis = [coefficients([mp.mpf(int(i == j)) for i in range(n)], first) for j in range(n)]
    queries = [("n"+str(j), nodes[j], p[j]) for j in sorted({0, n//2, n-1})]
    queries += [(str(t), mp.mpf(t), dtype(t)) for t in (-1.0, 1.0, 0.234375)
                if all(abs(mp.mpf(t)-v) >= mp.mpf(2)**-10 *
                       (abs(nodes[min(j+1, n-1)]-nodes[max(j-1, 0)]) or 1)
                       for j, v in enumerate(nodes))]
    checks = []
    for token, x, xf in queries:
        oracle = series_derivative(c, x)
        unit = mp.mpf(float(np.finfo(dtype).eps))*max(map(abs, samples))*sum(
            abs(series_derivative(b, x)) for b in basis)
        error = abs(mp.mpf(mirror(p, y, xf, first))-oracle)/(unit or 1)
        k = 2**max(5, int(mp.ceil(mp.log(max(1, 4*error), 2))))
        coarse = np.polynomial.chebyshev.chebval(float(x), np.polynomial.chebyshev.chebder(
            np.polynomial.chebyshev.chebfit(p.astype(float), y.astype(float), n-1)))
        checks.append(",".join(map(str, (token, float(oracle), float(unit), k, coarse))))
    return "\t".join((",".join(map(str, map(float, y))), ";".join(checks)))


def main() -> None:
    """Write both float files, with provenance and error cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    mp.mp.dps = 60
    folder = Path(__file__).resolve().parents[2] / "tests" / "data"
    folder.mkdir(exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (f"# gen_bary_derivative.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; date {args.date}; dps 60\n"
                  "# Bound: k eps max|f| sum|l_j'(x)|; k power of two >=32, "
                  ">=4 mirror error.\n"
                  "# key function; samples/queries for second then first kind.\n"
                  "# Queries: token,oracle,unit,k,numpy; nJ uses node J.\n")
        rows = ["\t".join(("barycentric_derivative", name, row(name, n, 0, dtype),
                            row(name, n, 1, dtype))) for name in ("exp", "runge", "poly5")
                for n in (1, 2, 3, 8, 17, 33)]
        rows += ["error\t"+case for case in ("empty", "large", "values_nan", "values_inf",
                                           "x_nan", "x_inf", "order")]
        (folder / f"bary_derivative{suffix}.tsv").write_text(
            header+"\n".join(rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
