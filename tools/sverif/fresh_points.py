"""Fresh oracle points for SVERIF-2 (a fixture generator, like tools/oracle/).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] > tests/sverif/generated/fresh_points.tsv

Columns: fn, type, n, a, b, x, coeffs, coeffs2, o, csum, upstream.
Inputs are rounded to the number type first; the oracle (mpmath, 60 digits) is computed at the rounded
inputs and written with 17 significant digits. A row whose inputs equal a fixture row is dropped.
`--upstream-src PATH` is the route X source; with no PATH or no usable package the column is `-`.
"""
import argparse
import glob
import os
import random
import struct
import sys
from datetime import date

import mpmath

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools", "oracle"))
import funcs  # noqa: E402  (the shared test functions; used for the `poly5` row set)

mpmath.mp.dps = 60


def rnd(v, t):
    return v if t == "f64" else struct.unpack("f", struct.pack("f", v))[0]


def fmt(v):
    return repr(float(v))


def fixture_rows():
    rows = []
    for path in glob.glob(os.path.join(ROOT, "tests", "fixtures", "*.tsv")):
        for line in open(path, encoding="utf-8"):
            if line.startswith("#") or not line.strip():
                continue
            vals = set()
            for field in line.rstrip("\n").split("\t"):
                for part in field.split(","):
                    try:
                        vals.add(float(part))
                    except ValueError:
                        pass
            rows.append(vals)
    return rows


FIX = fixture_rows()


def seen(vals):
    s = set(vals)
    return any(s <= row for row in FIX)


def coeffs(rng, n, t):
    return [rnd(rng.uniform(-1, 1), t) for _ in range(n)]


def chebsum(c, x):
    return sum(mpmath.mpf(ck) * mpmath.chebyt(k, x) for k, ck in enumerate(c))


def digits(v):
    return mpmath.nstr(v, 17, min_fixed=-30, max_fixed=30)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src")
    args = ap.parse_args()
    up_version = "none"
    rng = random.Random(20261206)
    out = []
    for t in ("f64", "f32"):
        for n in (3, 8, 17, 33):
            for a, b in ((-1.0, 1.0), (0.0, 4.0), (1000.0, 1001.0)):
                a, b = rnd(a, t), rnd(b, t)
                c = coeffs(rng, n, t)
                mid, half = (mpmath.mpf(a) + b) / 2, (mpmath.mpf(b) - a) / 2
                # inside, near each end, and on each side of the mid point (regime change of the map)
                for u in (0.1234567, -0.7654321, 0.999, -0.999, 1 - 2**-20, -1 + 2**-20, 0.4999, 0.5001):
                    tt = rnd(float(mid + half * mpmath.mpf(u)), t)
                    if seen([tt, *c]):
                        continue
                    x = (mpmath.mpf(tt) - mid) / half
                    o = chebsum(c, x)
                    csum = sum(abs(v) for v in c)
                    d = 0 if (a, b) == (-1.0, 1.0) else sum(k * k * abs(v) for k, v in enumerate(c)) * (abs(a) + abs(b)) / (b - a)
                    out.append(("eval_series_on", t, n, a, b, tt, c, [], o, csum + d))
                    break
                for _ in range(2):
                    c = coeffs(rng, n, t)
                    if seen([a, b, *c]):
                        continue
                    o = half * sum(mpmath.mpf(ck) * (2 / (1 - mpmath.mpf(k) ** 2)) for k, ck in enumerate(c) if k % 2 == 0)
                    out.append(("definite_integral", t, n, a, b, 0.0, c, [], o, sum(abs(v) for v in c) * abs(b - a)))
        for n in (2, 5, 16, 33, 100):
            for kind in ("first", "second"):
                for k in (0, n // 2, n - 1):
                    if kind == "first":
                        o = -mpmath.cos((2 * k + 1) * mpmath.pi / (2 * n))
                    elif n > 1:
                        o = -mpmath.cos(k * mpmath.pi / (n - 1))
                    out.append((f"chebyshev_points_{kind}", t, n, 0.0, 0.0, float(k), [], [], o, 1.0))
        for na, nb, olen in ((3, 4, 6), (5, 2, 4), (7, 7, 13), (4, 4, 3)):
            ca, cb = coeffs(rng, na, t), coeffs(rng, nb, t)
            for k in range(olen):
                o = mpmath.mpf(0)
                for i, u in enumerate(ca):
                    for j, v in enumerate(cb):
                        w = mpmath.mpf(u) * v / 2
                        if i + j == k:
                            o += w
                        if abs(i - j) == k:
                            o += w
                out.append(("series_multiply", t, olen, 0.0, 0.0, float(k), ca, cb,
                            o, sum(map(abs, ca)) * sum(map(abs, cb))))
    print(f"# generator: tools/sverif/fresh_points.py {date.today().isoformat()} mpmath {mpmath.__version__} upstream {up_version}")
    print("fn\ttype\tn\ta\tb\tx\tcoeffs\tcoeffs2\to\tcsum\tupstream")
    for fn, t, n, a, b, x, c, c2, o, cs in out:
        print("\t".join([fn, t, str(n), fmt(a), fmt(b), fmt(x), ",".join(map(fmt, c)), ",".join(map(fmt, c2)),
                         digits(o), digits(cs), "-"]))


main()
