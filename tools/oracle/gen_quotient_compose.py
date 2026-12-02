"""Generate quotient and composition rows: mpmath at 60 digits, numpy float64 coarse check."""
import argparse
import datetime as dt
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
from numpy.polynomial import chebyshev as ch

mp.mp.dps = 60
NS = (1, 2, 3, 5, 8, 16, 33, 64)


def points(n: int) -> list:
    """Return the points of the second kind in rising order."""
    return [mp.mpf(0)] if n == 1 else [-mp.cos(mp.pi * j / (n - 1)) for j in range(n)]


def evaluate(c: list, x: object) -> object:
    """Evaluate a series with the Clenshaw recurrence at 60 digits."""
    b1 = b2 = mp.mpf(0)
    for v in reversed(c[1:]):
        b1, b2 = 2 * x * b1 - b2 + v, b1
    return x * b1 - b2 + c[0]


def dct(values: list, number: object = mp.mpf, cosine: object = mp.cos) -> list:
    """Return the coefficients from the discrete cosine sums of the samples."""
    n = len(values)
    if n == 1:
        return [values[0]]
    out = []
    for k in range(n):
        total = number(0)
        for j, v in enumerate(values):
            w = v / 2 if j in (0, n - 1) else v
            total += w * (-1) ** k * cosine(np.pi * j * k / (n - 1) if number is not mp.mpf
                                            else mp.pi * j * k / (n - 1))
        total = total * 2 / (n - 1)
        out.append(total / 2 if k in (0, n - 1) else total)
    return out


def cell(values: object) -> str:
    """Write a list of numbers."""
    return ",".join(repr(float(v)) for v in values)


def row(op: str, a: list, b: list, n: int, dtype: type) -> str:
    """Return one data row: O, X, unit and k."""
    a, b = ([float(dtype(v)) for v in s] for s in (a, b))
    xs = points(n)
    ma, mb = ([mp.mpf(v) for v in s] for s in (a, b))
    if op == "series_quotient":
        values = [evaluate(ma, x) / evaluate(mb, x) for x in xs]
    else:
        values = [evaluate(ma, evaluate(mb, x)) for x in xs]
    oracle = dct(values)
    eps = float(np.finfo(dtype).eps)
    unit = eps * float(sum(abs(c) for c in oracle) + max(abs(v) for v in values))
    # X: numpy float64 samples and a direct DCT-I
    nx = [float(x) for x in xs]
    na, nb = np.array(a), np.array(b)
    if op == "series_quotient":
        coarse = [ch.chebval(x, na) / ch.chebval(x, nb) for x in nx]
    else:
        coarse = [ch.chebval(ch.chebval(x, nb), na) for x in nx]
    coarse = [float(c) for c in dct(coarse, float, np.cos)]
    scale = float(sum(abs(c) for c in oracle)) + 1.0
    if max(abs(float(o) - x) for o, x in zip(oracle, coarse, strict=True)) > 1e-10 * scale:
        message = f"mirror disagrees: {op} n={n}"
        raise SystemExit(message)
    # k: typed mirror, samples and sums in the row type
    ta, tb = np.array(a, dtype=dtype), np.array(b, dtype=dtype)
    tx = np.array([float(x) for x in xs], dtype=dtype)
    if op == "series_quotient":
        typed = ch.chebval(tx, ta) / ch.chebval(tx, tb)
    else:
        typed = ch.chebval(ch.chebval(tx, tb), ta)
    typed = [float(c) for c in dct(list(typed), dtype, np.cos)]
    err = max(abs(float(o) - t) for o, t in zip(oracle, typed, strict=True))
    k = 16
    while k < 4 * err / unit:
        k *= 2
    return "\t".join((op, cell(a), cell(b), str(n), cell(oracle), cell(coarse), repr(unit), str(k)))


def generate(dtype: type, root: Path, date: str) -> None:
    """Write one data file."""
    rng = np.random.default_rng(20261202)
    lines = [(f"# gen_quotient_compose.py v1; Python {platform.python_version()}; "
              f"numpy {np.__version__}; mpmath {mp.__version__}; {date}; precision 60 digits"),
             ("# unit: eps*(sum|c_O|+max|sample|); bound k*unit, "
              "k=2^p>=16 and >=4*typed mirror error/unit"),
             "# columns: op a b n O X unit k; error rows: op a b n error Variant name work_len"]
    for n in NS:
        nb = int(rng.integers(1, 5))
        b = [2.0, *(rng.uniform(-1, 1, nb - 1) / nb)]
        a = list(rng.uniform(-1, 1, int(rng.integers(1, 7))))
        lines.append(row("series_quotient", a, b, n, dtype))
        f = list(rng.uniform(-1, 1, int(rng.integers(1, 9))))
        g = list(rng.uniform(-1, 1, 3) * 0.3)
        lines.append(row("series_compose", f, g, n, dtype))
    for n in (5, 8, 16, 33):
        q = list(rng.uniform(-1, 1, 3))
        b = [2.0, 0.25, -0.125]
        a = list(ch.chebmul(q, b))
        lines.append(row("series_quotient", a, b, n, dtype))
    for n in (8, 16, 33, 64):
        for m, k in ((2, 3), (3, 2), (5, 1), (1, 4)):
            f = [0.0] * m + [1.0]
            g = [0.0] * k + [1.0]
            lines.append(row("series_compose", f, g, n, dtype))
    for n in (3, 9):
        lines.append(row("series_compose", [0.5, 0.25, -0.125], [0.0, 1.0], n, dtype))
        lines.append(row("series_quotient", [1.0, 0.5], [1.0], n, dtype))
    for op, a, b, n, variant, name, wl in (
        ("series_quotient", [1.0], [1.0, -1.0], 5, "InvalidInput", "b", 10),
        ("series_quotient", [1.0], [0.0], 3, "InvalidInput", "b", 6),
        ("series_quotient", [1.0], [float("nan")], 3, "InvalidInput", "b", 6),
        ("series_quotient", [float("inf")], [1.0], 3, "InvalidInput", "a", 6),
        ("series_quotient", [1.0], [1.0], 3, "SliceTooShort", "work", 5),
        ("series_compose", [1.0, 1.0], [0.0, 1.5], 4, "InvalidInput", "g", 8),
        ("series_compose", [1.0], [0.0, 1.0], 0, "EmptySlice", "coeffs", 8),
    ):
        lines.append("\t".join((op, cell(a), cell(b), str(n), "error", variant, name, str(wl))))
    suffix = "_f32" if dtype is np.float32 else ""
    (root / f"quotient_compose{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    out = Path(__file__).resolve().parents[2] / "tests" / "data"
    for kind in (np.float64, np.float32):
        generate(kind, out, args.date.isoformat())
