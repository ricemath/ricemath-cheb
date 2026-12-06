"""Fresh oracle points for SVERIF-2 (a fixture generator, like tools/oracle/).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] > OUTPUT.tsv

Columns: fn, type, n, a, b, x, coeffs, coeffs2, o, csum, upstream.
Inputs are rounded to the number type first. The oracle (mpmath, 60 digits) is computed at the
rounded inputs and written with 17 significant digits. A row whose inputs are all in one fixture
row is dropped. `--upstream-src PATH` names the route X source: no usable package is read, so the
column is `-` and the header says `upstream none`.
"""

import argparse
import struct
from datetime import UTC, datetime
from pathlib import Path

import mpmath

ROOT = Path(__file__).resolve().parents[2]
mpmath.mp.dps = 60
Row = tuple[str, str, int, float, float, float, list[float], list[float], mpmath.mpf, mpmath.mpf]


def rnd(v: float, t: str) -> float:
    """Round `v` to the number type `t`."""
    return v if t == "f64" else struct.unpack("f", struct.pack("f", v))[0]


def numbers(line: str) -> set[float]:
    """Every number of a fixture line, lists split."""
    vals: set[float] = set()
    for field in line.rstrip("\n").split("\t"):
        for part in field.split(","):
            try:
                vals.add(float(part))
            except ValueError:
                continue
    return vals


def fixture_rows() -> list[set[float]]:
    """Return the number set of each fixture data row."""
    rows = []
    for path in sorted((ROOT / "tests" / "fixtures").glob("*.tsv")):
        with path.open(encoding="utf-8") as handle:
            rows.extend(numbers(ln) for ln in handle if ln.strip() and not ln.startswith("#"))
    return rows


def digits(v: mpmath.mpf) -> str:
    """17 significant digits."""
    return mpmath.nstr(v, 17, min_fixed=-30, max_fixed=30)


def draw(rng: list[int], n: int, t: str) -> list[float]:
    """`n` coefficients in (-1, 1), rounded to `t`."""
    out = []
    for _ in range(n):
        rng[0] = (rng[0] * 6364136223846793005 + 1442695040888963407) % 2**64
        out.append(rnd(rng[0] / 2**63 - 1, t))
    return out


def eval_rows(rng: list[int], t: str, fix: list[set[float]]) -> list[Row]:
    """Clenshaw sums and definite integrals on three intervals."""
    out: list[Row] = []
    for n in (3, 8, 17, 33):
        for lo, hi in ((-1.0, 1.0), (0.0, 4.0), (1000.0, 1001.0)):
            a, b = rnd(lo, t), rnd(hi, t)
            mid, half = (mpmath.mpf(a) + b) / 2, (mpmath.mpf(b) - a) / 2
            c = draw(rng, n, t)
            csum = sum(abs(v) for v in c)
            extra = (
                0
                if (a, b) == (-1.0, 1.0)
                else sum(k * k * abs(v) for k, v in enumerate(c)) * (abs(a) + abs(b)) / (b - a)
            )
            # inside, near each end, and on each side of the mid point
            for u in (0.1234567, -0.7654321, 0.999, -0.999, 1 - 2**-20, 0.4999, 0.5001):
                tt = rnd(float(mid + half * mpmath.mpf(u)), t)
                if {tt, *c} <= set().union(*fix):
                    continue
                x = (mpmath.mpf(tt) - mid) / half
                o = sum(mpmath.mpf(ck) * mpmath.chebyt(k, x) for k, ck in enumerate(c))
                out.append(("eval_series_on", t, n, a, b, tt, c, [], o, csum + extra))
            c = draw(rng, n, t)
            o = half * sum(
                mpmath.mpf(ck) * 2 / (1 - mpmath.mpf(k) ** 2)
                for k, ck in enumerate(c)
                if k % 2 == 0
            )
            out.append(
                (
                    "definite_integral",
                    t,
                    n,
                    a,
                    b,
                    0.0,
                    c,
                    [],
                    o,
                    sum(abs(v) for v in c) * abs(b - a),
                )
            )
    return out


def point_rows(t: str) -> list[Row]:
    """Chebyshev points of both kinds at the first, middle and last index."""
    out: list[Row] = []
    for n in (2, 5, 16, 33, 100):
        for k in (0, n // 2, n - 1):
            first = -mpmath.cos((2 * k + 1) * mpmath.pi / (2 * n))
            second = -mpmath.cos(k * mpmath.pi / (n - 1))
            out.append(
                ("chebyshev_points_first", t, n, 0.0, 0.0, float(k), [], [], first, mpmath.mpf(1))
            )
            out.append(
                ("chebyshev_points_second", t, n, 0.0, 0.0, float(k), [], [], second, mpmath.mpf(1))
            )
    return out


def product_rows(rng: list[int], t: str) -> list[Row]:
    """Prefixes of Chebyshev products, with T_i T_j = (T_{i+j} + T_{|i-j|}) / 2."""
    out: list[Row] = []
    for na, nb, olen in ((3, 4, 6), (5, 2, 4), (7, 7, 13), (4, 4, 3)):
        ca, cb = draw(rng, na, t), draw(rng, nb, t)
        for k in range(olen):
            o = mpmath.mpf(0)
            for i, u in enumerate(ca):
                for j, v in enumerate(cb):
                    half = mpmath.mpf(u) * v / 2
                    o += half * ((i + j == k) + (abs(i - j) == k))
            csum = sum(map(abs, ca)) * sum(map(abs, cb))
            out.append(("series_multiply", t, olen, 0.0, 0.0, float(k), ca, cb, o, csum))
    return out


def main() -> None:
    """Write the tsv on standard output."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src")
    ap.parse_args()
    fix = fixture_rows()
    rng = [20261206]
    out: list[Row] = []
    for t in ("f64", "f32"):
        out += eval_rows(rng, t, fix) + point_rows(t) + product_rows(rng, t)
    today = datetime.now(tz=UTC).date().isoformat()
    print(
        f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__}"
        " upstream none"
    )
    print("fn\ttype\tn\ta\tb\tx\tcoeffs\tcoeffs2\to\tcsum\tupstream")
    for fn, t, n, a, b, x, c, c2, o, cs in out:
        cols = [
            fn,
            t,
            str(n),
            repr(a),
            repr(b),
            repr(x),
            ",".join(map(repr, c)),
            ",".join(map(repr, c2)),
            digits(o),
            digits(cs),
            "-",
        ]
        print("\t".join(cols))


main()
