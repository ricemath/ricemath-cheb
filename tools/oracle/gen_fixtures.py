"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, numpy and sympy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: mpmath at DPS digits (exact sums of mpmath values: the cosine sums of the transforms,
mpmath.chebyt for series values, the Lagrange form for interpolation, mpmath.eig for
eigenvalues, mpmath.polyroots for roots). Route S, a second independent calculation that the
run checks against route O (the run fails when they differ): exact rational Chebyshev
coefficients from sympy for polynomials (calculus, products, the polynomial test functions),
the closed form 2 I_k(1) of the Chebyshev series of exp (with its aliasing sum), cos(k acos x)
for series values, the trace and determinant for eigenvalues, the constructed roots for root
sets. Route X: numpy.polynomial.chebyshev in float64, a coarse check only (a row whose route X
value differs is listed in a note). The tolerance factor k of each file is the smallest power
of two at least 4 times the largest error of a straight float implementation in the type
(numpy, the methods of the specs), with a floor. Nothing here calls the crate.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import os
import sys
import time
import warnings
from fractions import Fraction
from importlib import import_module
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from collections.abc import Iterable, Sequence

sys.path.insert(0, str(Path(__file__).resolve().parent))

import funcs

# These packages are needed only when the offline oracle is run.
mpmath = import_module("mpmath")
np = import_module("numpy")
npc = import_module("numpy.polynomial.chebyshev")
sympy = import_module("sympy")
mpf = mpmath.mpf

GENERATOR_VERSION = "1.0"
DPS = 60
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
MAX_POINTS = 4097
X_DROP = 1e-9
KINDS = ("first", "second")
X_UNIT = [
    -1.0,
    -0.96875,
    -0.875,
    -0.7,
    -0.375,
    -0.125,
    0.0,
    0.0625,
    0.3,
    0.5,
    0.75,
    0.9375,
    0.999,
    1.0,
]


Scalar = int | float | Fraction | mpmath.mpf
Dtype = type[np.float32] | type[np.float64]
Rows = list[list[str | None]]


class FixtureHeader(NamedTuple):
    """Hold the text fields of a fixture header."""

    versions: str
    what: str
    columns: list[str]
    rules: list[str]
    notes: list[str]


DENSITY = 1


def dense_grid(values: Sequence[int] | Sequence[float], density: int) -> list[int] | list[float]:
    """Keep the original points and split gaps until the grid is density times larger.

    Integer grids stop when every integer in the original range is present.
    A singleton has no gap and stays unchanged.
    """
    if density == 1 or len(values) < 2:
        return list(values)
    out = sorted(set(values))
    integer = all(isinstance(v, int) for v in out)
    target = density * len(out)
    if integer:
        target = min(target, out[-1] - out[0] + 1)
    while len(out) < target:
        i = max(range(len(out) - 1), key=lambda j: out[j + 1] - out[j])
        a, b = out[i : i + 2]
        mid = (a + b) // 2 if integer else a + (b - a) / 2
        if mid in (a, b):
            break
        out.insert(i + 1, mid)
    return out


def dense_sets(cases: list[tuple[str, int]]) -> list[tuple[str, int]]:
    """Refine the length grid separately for each coefficient pattern."""
    if DENSITY == 1:
        return cases
    patterns = dict.fromkeys(pattern for pattern, _ in cases)
    return [
        (pattern, n)
        for pattern in patterns
        for n in dense_grid([n for p, n in cases if p == pattern], DENSITY)
    ]


def dense_pairs(na: int, nb: int) -> list[tuple[int, int]]:
    """Sample distinct length pairs within the original pair's bounds."""
    if DENSITY == 1:
        return [(na, nb)]
    indices = dense_grid([0, na * nb - 1], DENSITY) if na * nb > 1 else [0]
    return [(i // nb + 1, i % nb + 1) for i in indices]


def dense_intervals(intervals: list[tuple[float, float]]) -> list[tuple[float, float]]:
    """Keep each interval and add intervals with the same left end and shorter widths."""
    if DENSITY == 1:
        return intervals
    return [
        (a, a + (b - a) * width) for a, b in intervals for width in dense_grid([0.5, 1.0], DENSITY)
    ]


# ---------------------------------------------------------------- number text


def fmt(v: Scalar) -> str:
    """Format a scalar as a binary64 value."""
    v = float(v)
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def flist(vs: Iterable[Scalar]) -> str:
    """Format scalar values as a comma separated field."""
    vs = list(vs)
    return ",".join(fmt(v) for v in vs) if vs else "-"


def rnd(v: Scalar, kind: str) -> float:
    """V rounded to the type (inputs of the f32 files), as a Python float."""
    return float(np.float32(v)) if kind == "f32" else float(v)


def pow2ceil(v: Scalar) -> int:
    """Return the smallest power of two at least as large as v."""
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def kfac(worst: float, floor: int) -> int:
    """Return a tolerance factor with the given floor."""
    return max(floor, pow2ceil(4 * worst))


# ---------------------------------------------------------------- nodes and maps


def nodes_mp(kind: str, n: int) -> list[mpmath.mpf]:
    """Chebyshev points in rising order, exact (mpmath)."""
    if kind == "second":
        if n == 1:
            return [mpf(0)]
        m = n - 1
        return [mpmath.sin(mpmath.pi * (2 * j - m) / (2 * m)) for j in range(n)]
    return [mpmath.sin(mpmath.pi * (2 * j + 1 - n) / (2 * n)) for j in range(n)]


def nodes_t(kind: str, n: int, dt: Dtype) -> np.ndarray:
    """Compute points with the spec sine form and exact ends and middle."""
    pi = dt(np.pi)
    out = np.zeros(n, dtype=dt)
    if kind == "second":
        if n == 1:
            return out
        m = n - 1
        for j in range(n):
            out[j] = np.sin(pi * dt(2 * j - m) / dt(2 * m))
        out[0], out[m] = dt(-1), dt(1)
        if m % 2 == 0:
            out[m // 2] = dt(0)
        return out
    for j in range(n):
        out[j] = np.sin(pi * dt(2 * j + 1 - n) / dt(2 * n))
    if n % 2 == 1:
        out[n // 2] = dt(0)
    return out


def map_mp(x: Scalar, a: Scalar, b: Scalar) -> mpmath.mpf:
    """Map a unit point to the interval at oracle precision."""
    return mpf(a) / 2 + mpf(b) / 2 + (mpf(b) / 2 - mpf(a) / 2) * x


def map_t(x: np.ndarray, a: Scalar, b: Scalar, dt: Dtype) -> np.ndarray:
    """Interval::from_unit of the seed: mid + half x, with the ends exact."""
    a, b = dt(a), dt(b)
    mid = dt(0.5) * a + dt(0.5) * b
    half = dt(0.5) * b - dt(0.5) * a
    out = mid + half * x
    out = np.where(x == dt(-1), a, out)
    return np.where(x == dt(1), b, out).astype(dt)


# ---------------------------------------------------------------- transforms


DCT_CACHE = {}


def dct_mp(kind: str, vals: Sequence[Scalar]) -> list[mpmath.mpf]:
    """Exact coefficients of the interpolant of vals at the points of the kind (rising order)."""
    n = len(vals)
    key = (kind, tuple(vals))
    if key in DCT_CACHE:
        return DCT_CACHE[key]
    if n == 1:
        out = [vals[0]]
    elif kind == "second":
        m = n - 1
        tab = [mpmath.cos(mpmath.pi * r / m) for r in range(2 * m)]
        v = list(vals)
        v[0], v[m] = v[0] / 2, v[m] / 2
        out = []
        for k in range(n):
            s = mpmath.fsum(v[j] * tab[(k * j) % (2 * m)] for j in range(n))
            c = 2 * s / m * (-1 if k % 2 else 1)
            out.append(c / 2 if k in (0, m) else c)
    else:
        tab = [mpmath.cos(mpmath.pi * r / (2 * n)) for r in range(4 * n)]
        out = []
        for k in range(n):
            s = mpmath.fsum(vals[j] * tab[(k * (2 * j + 1)) % (4 * n)] for j in range(n))
            c = 2 * s / n * (-1 if k % 2 else 1)
            out.append(c / 2 if k == 0 else c)
    DCT_CACHE[key] = out
    return out


def dct_t(kind: str, v: np.ndarray, dt: Dtype) -> np.ndarray:
    """Compute the straight float transform of the spec.

    Use direct cosine sums, reduced angle indices and sequential summation in the type.
    """
    v = np.asarray(v, dtype=dt)
    n = len(v)
    if n == 1:
        return v.copy()
    pi = dt(np.pi)
    kk = np.arange(n)[:, None]
    jj = np.arange(n)[None, :]
    with np.errstate(all="ignore"):
        if kind == "second":
            m = n - 1
            tab = np.cos(pi * np.arange(2 * m).astype(dt) / dt(m)).astype(dt)
            w = v.copy()
            w[0] = w[0] * dt(0.5)
            w[m] = w[m] * dt(0.5)
            terms = (tab[(kk * jj) % (2 * m)] * w[None, :]).astype(dt)
            s = np.cumsum(terms, axis=1, dtype=dt)[:, -1]
            c = (s * (dt(2) / dt(m))).astype(dt)
            c[0] = c[0] * dt(0.5)
            c[m] = c[m] * dt(0.5)
        else:
            tab = np.cos(pi * np.arange(4 * n).astype(dt) / dt(2 * n)).astype(dt)
            terms = (tab[(kk * (2 * jj + 1)) % (4 * n)] * v[None, :]).astype(dt)
            s = np.cumsum(terms, axis=1, dtype=dt)[:, -1]
            c = (s * (dt(2) / dt(n))).astype(dt)
            c[0] = c[0] * dt(0.5)
        c[1::2] = -c[1::2]
    return c


def clenshaw_t(c: Sequence[Scalar], x: np.ndarray, dt: Dtype) -> np.ndarray:
    """Clenshaw sum in the type, vectorized over x."""
    c = np.asarray(c, dtype=dt)
    x = np.asarray(x, dtype=dt)
    b1 = np.zeros_like(x)
    b2 = np.zeros_like(x)
    with np.errstate(all="ignore"):
        for k in range(len(c) - 1, 0, -1):
            b1, b2 = (c[k] + dt(2) * x * b1 - b2).astype(dt), b1
        return (c[0] + x * b1 - b2).astype(dt)


CHEBYT_CACHE = {}


def series_mp(c: Sequence[Scalar], x: Scalar) -> mpmath.mpf:
    """Evaluate a Chebyshev series at oracle precision."""
    if DENSITY > 1:
        # Precision belongs in the key because the oracle changes it for some checks.
        key = (x, mpmath.mp.dps)
        if len(CHEBYT_CACHE) >= 1024:
            CHEBYT_CACHE.clear()
        values = CHEBYT_CACHE.setdefault(key, [])
        values.extend(mpmath.chebyt(k, x) for k in range(len(values), len(c)))
        return mpmath.fsum(mpf(v) * values[k] for k, v in enumerate(c))
    return mpmath.fsum(mpf(c[k]) * mpmath.chebyt(k, x) for k in range(len(c)))


def series_cos(c: Sequence[Scalar], x: Scalar) -> mpmath.mpf:
    """Evaluate a Chebyshev series with the cosine definition."""
    th = mpmath.acos(x)
    return mpmath.fsum(mpf(c[k]) * mpmath.cos(k * th) for k in range(len(c)))


# ---------------------------------------------------------------- exact rational helpers (route S)


def power_to_cheb(p: Sequence[Scalar]) -> list[Fraction]:
    """Convert exact power coefficients to Chebyshev coefficients.

    p[i] is the Fraction coefficient of x^i.
    """
    p = list(p)
    d = len(p) - 1
    out = [Fraction(0)] * (d + 1)
    tk = [[Fraction(1)], [Fraction(0), Fraction(1)]]
    for k in range(2, d + 1):
        a = [Fraction(0)] + [2 * v for v in tk[k - 1]]
        b = tk[k - 2] + [Fraction(0)] * (len(a) - len(tk[k - 2]))
        tk.append([x - y for x, y in zip(a, b, strict=True)])
    for k in range(d, -1, -1):
        lead = p[k] / tk[k][k]
        out[k] = lead
        for i in range(k + 1):
            p[i] -= lead * tk[k][i]
    return out


def cheb_to_power(c: Sequence[Scalar]) -> list[Fraction]:
    """Convert Chebyshev coefficients to exact power coefficients."""
    x = sympy.Symbol("x")
    poly = sum(
        sympy.Rational(Fraction(v).numerator, Fraction(v).denominator) * sympy.chebyshevt(k, x)
        for k, v in enumerate(c)
    )
    poly = sympy.Poly(sympy.expand(poly), x)
    co = [
        Fraction(int(sympy.fraction(v)[0]), int(sympy.fraction(v)[1]))
        for v in reversed(poly.all_coeffs())
    ]
    return co + [Fraction(0)] * (len(c) - len(co))


def check_close(what: str, a: Scalar, b: Scalar, scale: Scalar) -> None:
    """Check agreement between the two oracle routes."""
    if abs(mpf(a) - mpf(b)) > mpf(10) ** (-(DPS - 20)) * (scale + 1):
        message = f"route S check failed: {what}: {a} vs {b}"
        raise SystemExit(message)


# ---------------------------------------------------------------- points.tsv


def points_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the points fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], 0.0
    sizes = [1, 2, 3, 4, 5, 8, 9, 16, 17, 33, 64, 65, 129, 1024, 1025, MAX_POINTS]
    for kind in KINDS:
        for n in dense_grid(sizes, DENSITY):
            xs = nodes_mp(kind, n)
            ws = bary_weights_mp(kind, n)
            xt = nodes_t(kind, n, dt)
            worst = max(worst, *(abs(float(xt[j]) - float(xs[j])) / eps for j in range(n)))
            for j in range(n):
                # route S: the cosine form at 60 digits
                alt = (
                    -mpmath.cos(
                        mpmath.pi * j / (n - 1)
                        if kind == "second"
                        else mpmath.pi * (2 * j + 1) / (2 * n)
                    )
                    if (n > 1 or kind == "first")
                    else mpf(0)
                )
                check_close(f"point {kind} n={n} j={j}", xs[j], alt, 1)
                rows.append([kind, str(n), str(j), fmt(xs[j]), fmt(ws[j]), None])
    k = str(kfac(worst, 4))
    for r in rows:
        r[5] = k
    notes.append(f"largest straight-float error of the points (sine form): {worst:.2f} eps")
    return rows


def bary_weights_mp(kind: str, n: int) -> list[mpmath.mpf]:
    """Return the closed form barycentric weights."""
    if kind == "second":
        if n == 1:
            return [mpf(1)]
        return [mpf((-1) ** j) / (2 if j in (0, n - 1) else 1) for j in range(n)]
    return [(-1) ** j * mpmath.sin(mpmath.pi * (2 * j + 1) / (2 * n)) for j in range(n)]


# ---------------------------------------------------------------- coeffs.tsv


COEFF_SIZES = {
    "const3": [1, 2, 17],
    "line": [2, 3, 17],
    "poly5": [6, 9, 33],
    "exp": [1, 5, 17, 33],
    "runge": [17, 65, 129, 1025],
    "nearpole": [33, 129],
    "abs": [16, 17],
    "osc": [17, 33],
}


def f_mp(name: str, t: Scalar) -> mpmath.mpf:
    """Evaluate a test function at oracle precision."""
    return funcs.value(name, t, mpmath.exp, mpmath.sin)


def df_mp(name: str, t: Scalar) -> mpmath.mpf:
    """Evaluate a test derivative at oracle precision."""
    return funcs.derivative(name, t, mpmath.exp, mpmath.cos)


def f_t(name: str, t: Scalar, dt: Dtype) -> np.ndarray:
    """Evaluate a test function in the target type."""
    with np.errstate(all="ignore"):
        return np.array([funcs.value(name, dt(v), np.exp, np.sin) for v in t], dtype=dt)


def exp_cheb_closed(n: int, kind: str, a: Scalar, b: Scalar) -> list[mpmath.mpf]:
    """Compute the exp interpolant coefficients from its closed form series (route S).

    Use exp(mid + half x) = e^mid (I_0(half) + 2 sum_{l >= 1} I_l(half) T_l(x)).
    For second kind points, m = n - 1 and T_{2jm +- k} maps to T_k.
    For first kind points, T_{2jn +- k} maps to (-1)^j T_k.
    """
    mid, half = mpf(a) / 2 + mpf(b) / 2, mpf(b) / 2 - mpf(a) / 2
    em = mpmath.exp(mid)

    def s(degree: int) -> mpmath.mpf:
        return em * (1 if degree == 0 else 2) * mpmath.besseli(degree, half)

    out = []
    if kind == "second":
        m = n - 1
        for k in range(n):
            if k == 0:
                out.append(s(0) + mpmath.fsum(s(2 * j * m) for j in range(1, 60)))
            elif k == m:
                out.append(mpmath.fsum(s((2 * j + 1) * m) for j in range(60)))
            else:
                out.append(
                    s(k) + mpmath.fsum(s(2 * j * m - k) + s(2 * j * m + k) for j in range(1, 60))
                )
    else:
        for k in range(n):
            if k == 0:
                out.append(s(0) + mpmath.fsum((-1) ** j * s(2 * j * n) for j in range(1, 60)))
            else:
                out.append(
                    s(k)
                    + mpmath.fsum(
                        (-1) ** j * (s(2 * j * n - k) + s(2 * j * n + k)) for j in range(1, 60)
                    )
                )
    return out


def check_coefficients(
    name: str, kind: str, c: Sequence[Scalar], interval: tuple[Scalar, Scalar]
) -> None:
    """Check coefficient values with the independent closed forms."""
    a, b = interval
    n = len(c)
    if name == "exp" and n > 1:
        alt = exp_cheb_closed(n, kind, a, b)
        for k in range(n):
            check_close(f"exp {kind} n={n} c_{k}", c[k], alt[k], abs(c[0]))
    if name in ("const3", "line", "poly5") and n > {"const3": 0, "line": 1, "poly5": 5}[name]:
        exact = poly_cheb(name, a, b)
        for k in range(n):
            check_close(
                f"{name} {kind} n={n} c_{k}",
                c[k],
                exact[k] if k < len(exact) else 0,
                abs(c[0]),
            )


def coeff_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the coeff fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows = []
    wvc = wcv = wf = 0.0
    for name in funcs.NAMES:
        for a, b in funcs.INTERVALS[name]:
            for kind in KINDS:
                for n in dense_grid(COEFF_SIZES[name], DENSITY):
                    xs = nodes_mp(kind, n)
                    ts = [map_mp(x, a, b) for x in xs]
                    vals = [f_mp(name, t) for t in ts]
                    c = dct_mp(kind, vals)
                    vscale = max(abs(v) for v in vals)
                    csum = mpmath.fsum(abs(v) for v in c)
                    dscale = max(abs(df_mp(name, t)) for t in ts) * max(abs(a), abs(b))
                    check_coefficients(name, kind, c, (a, b))
                    # route X (coarse): numpy chebfit at the same points in float64
                    xr = (
                        npc.chebfit(
                            np.array([float(x) for x in xs]),
                            np.array([float(v) for v in vals]),
                            n - 1,
                        )
                        if n > 1
                        else np.array([float(vals[0])])
                    )
                    if max(abs(float(xr[k]) - float(c[k])) for k in range(n)) > 1e-6 * float(
                        csum + 1
                    ):
                        notes.append(
                            f"{name} [{a}, {b}] {kind} n={n}: numpy chebfit differs by more than "
                            f"1e-6 * csum"
                        )
                    # tolerance measure: straight float transforms in the type
                    sq = math.sqrt(n)
                    vin = np.array([rnd(float(v), kind_t) for v in vals], dtype=dt)
                    ct = dct_t(kind, vin, dt)
                    wvc = max(
                        wvc,
                        max(abs(float(ct[k]) - float(c[k])) for k in range(n))
                        / (eps * float(vscale) * sq),
                    )
                    cin = np.array([rnd(float(v), kind_t) for v in c], dtype=dt)
                    xt = nodes_t(kind, n, dt)
                    vt = clenshaw_t(cin, xt, dt)
                    wcv = max(
                        wcv,
                        max(abs(float(vt[j]) - float(vals[j])) for j in range(n))
                        / (eps * float(csum) * sq),
                    )
                    tt = map_t(xt, rnd(a, kind_t), rnd(b, kind_t), dt)
                    cf = dct_t(kind, f_t(name, tt, dt), dt)
                    wf = max(
                        wf,
                        max(abs(float(cf[k]) - float(c[k])) for k in range(n))
                        / (eps * float(vscale + dscale) * sq),
                    )
                    rows.append(
                        [
                            name,
                            fmt(a),
                            fmt(b),
                            kind,
                            str(n),
                            flist(vals),
                            flist(c),
                            fmt(vscale),
                            fmt(csum),
                            fmt(dscale),
                            None,
                            None,
                            None,
                        ]
                    )
    ks = [str(kfac(wvc, 16)), str(kfac(wcv, 16)), str(kfac(wf, 16))]
    for r in rows:
        r[10:13] = ks
    notes.append(
        f"largest straight-float errors: values_to_coeffs {wvc:.2f}, coeffs_to_values {wcv:.2f}, "
        f"sampling of f {wf:.2f} (units of each check)"
    )
    return rows


def poly_cheb(name: str, a: Scalar, b: Scalar) -> list[mpmath.mpf]:
    """Route S: exact Chebyshev coefficients of the polynomial test functions on [a, b] (sympy)."""
    x = sympy.Symbol("x")
    a, b = (
        sympy.Rational(Fraction(a).numerator, Fraction(a).denominator),
        sympy.Rational(Fraction(b).numerator, Fraction(b).denominator),
    )
    t = (a + b) / 2 + (b - a) / 2 * x
    expr = {
        "const3": 3 + 0 * x,
        "line": 2 * t - 1,
        "poly5": t**5 - 2 * t**3 + sympy.Rational(1, 2) * t,
    }[name]
    poly = sympy.Poly(sympy.expand(expr), x)
    co = [
        Fraction(int(sympy.fraction(v)[0]), int(sympy.fraction(v)[1]))
        for v in reversed(poly.all_coeffs())
    ]
    return [mpf(v.numerator) / v.denominator for v in power_to_cheb(co)]


# ---------------------------------------------------------------- eval.tsv


def coeff_set(pattern: str, n: int) -> list[float]:
    """Return the coefficients of a test pattern."""
    if pattern == "mixed":
        return [((k * 37) % 17 - 8) / 16 for k in range(n)]
    if pattern == "decay":
        return [(-1) ** k / 2 ** (k // 2) for k in range(n)]
    return [1.0 if k == n - 1 else 0.0 for k in range(n)]  # unit: T_{n-1}


EVAL_SETS = (
    [("mixed", n) for n in (1, 2, 5, 16, 50)]
    + [("decay", n) for n in (2, 5, 16, 50)]
    + [("unit", n) for n in (1, 2, 8, 41)]
)
EVAL_INTERVALS = [(-1.0, 1.0), (0.0, 4.0), (-3.0, -2.5), (1000.0, 1001.0)]


def eval_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the eval fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], 0.0
    for pattern, n in dense_sets(EVAL_SETS):
        c = coeff_set(pattern, n)
        csum = sum(abs(v) for v in c)
        dsum = sum(k * k * abs(v) for k, v in enumerate(c))
        for a, b in EVAL_INTERVALS:
            s = 0.0 if (a, b) == (-1.0, 1.0) else (abs(a) + abs(b)) / (b - a)
            for x0 in dense_grid(X_UNIT, DENSITY):
                t = float(map_mp(mpf(x0), a, b))
                t = rnd(t, kind_t)
                x = (mpf(t) - (mpf(a) / 2 + mpf(b) / 2)) / (mpf(b) / 2 - mpf(a) / 2)
                if abs(x) > 1:
                    x = mpmath.sign(x)
                o = series_mp(c, x)
                check_close(f"eval {pattern}{n} x={x}", o, series_cos(c, x), csum)
                with np.errstate(all="ignore"):
                    tt = dt(t)
                    mid = dt(0.5) * dt(a) + dt(0.5) * dt(b)
                    half = dt(0.5) * dt(b) - dt(0.5) * dt(a)
                    xt = dt(-1) if tt == dt(a) else dt(1) if tt == dt(b) else (tt - mid) / half
                    y = clenshaw_t(np.array(c, dtype=dt), np.array([xt], dtype=dt), dt)[0]
                unit = eps * (csum + dsum * s)
                worst = max(worst, abs(float(y) - float(o)) / unit)
                rows.append(
                    [
                        f"{pattern}{n}",
                        fmt(a),
                        fmt(b),
                        fmt(t),
                        flist(c),
                        fmt(o),
                        mpmath.nstr(o, 30),
                        fmt(csum),
                        fmt(dsum * s),
                        None,
                    ]
                )
    k = str(kfac(worst, 16))
    for r in rows:
        r[9] = k
    notes.append(
        f"largest straight-float error of the Clenshaw sum: {worst:.2f} (units of the check)"
    )
    return rows


# Barycentric interpolation fixtures.


INTERP_CASES = (
    [("exp", n) for n in (1, 2, 5, 17)]
    + [("runge", n) for n in (17, 65)]
    + [("abs", n) for n in (16, 17)]
    + [("poly5", n) for n in (6, 9)]
)
X_INTERP = [-1.0, -0.999, -0.7, -0.3, 0.0, 0.123, 0.5, 0.9, 1.0, 0.70710678118654757]


def bary_t(kind: str, vals: Sequence[Scalar], x: Scalar, dt: Dtype) -> np.float32 | np.float64:
    """Evaluate the barycentric second form in the target type."""
    n = len(vals)
    xs = nodes_t(kind, n, dt)
    pi = dt(np.pi)
    if kind == "second":
        w = np.array([(-1) ** j * (0.5 if j in (0, n - 1) else 1.0) for j in range(n)], dtype=dt)
        if n == 1:
            w[0] = dt(1)
    else:
        w = np.array(
            [(-1) ** j * float(np.sin(pi * dt(2 * j + 1) / dt(2 * n))) for j in range(n)], dtype=dt
        )
    for j in range(n):
        if xs[j] == x:
            return vals[j]
    num = den = dt(0)
    for j in range(n):
        q = (w[j] / (x - xs[j])).astype(dt) if hasattr(w[j], "astype") else w[j] / (x - xs[j])
        num = dt(num + q * vals[j])
        den = dt(den + q)
    return dt(num / den)


def lagrange_basis(
    xs: Sequence[mpmath.mpf], x: Scalar, denominators: Sequence[mpmath.mpf] | None
) -> list[mpmath.mpf]:
    """Evaluate the Lagrange basis, with optional fixed nodal denominators."""
    n = len(xs)
    if denominators is not None:
        hit = next((j for j in range(n) if x == xs[j]), None)
        if hit is not None:
            return [mpf(int(j == hit)) for j in range(n)]
        product = mpmath.fprod(x - node for node in xs)
        return [product / ((x - xs[j]) * denominators[j]) for j in range(n)]
    ell = []
    for j in range(n):
        p = mpf(1)
        for i in range(n):
            if i != j:
                p *= (x - xs[i]) / (xs[j] - xs[i])
        ell.append(p)
    return ell


def interp_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the interp fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], dict.fromkeys(KINDS, 0.0)
    for name, n in dense_sets(INTERP_CASES):
        for kind in KINDS:
            xs = nodes_mp(kind, n)
            vals = [f_mp(name, x) for x in xs]
            vin = np.array([rnd(float(v), kind_t) for v in vals], dtype=dt)
            denominators = (
                [mpmath.fprod(xs[j] - xs[i] for i in range(n) if i != j) for j in range(n)]
                if DENSITY > 1
                else None
            )
            for x0 in dense_grid(X_INTERP, DENSITY):
                x = mpf(rnd(x0, kind_t))
                # Route S below still uses the barycentric second form.
                ell = lagrange_basis(xs, x, denominators)
                o = mpmath.fsum(ell[j] * vals[j] for j in range(n))
                lam = mpmath.fsum(abs(v) for v in ell) * max(abs(v) for v in vals)
                # route S: the barycentric second form at 60 digits with the closed-form weights
                ws = bary_weights_mp(kind, n)
                hit = [j for j in range(n) if abs(x - xs[j]) < mpf(10) ** -50]
                if hit:
                    alt = vals[hit[0]]
                else:
                    q = [ws[j] / (x - xs[j]) for j in range(n)]
                    alt = mpmath.fsum(q[j] * vals[j] for j in range(n)) / mpmath.fsum(q)
                check_close(f"interp {name} {kind} n={n} x={x}", o, alt, lam)
                with np.errstate(all="ignore"):
                    y = bary_t(kind, vin, dt(float(x)), dt)
                worst[kind] = max(worst[kind], abs(float(y) - float(o)) / (eps * float(lam)))
                rows.append(
                    [
                        kind,
                        name,
                        str(n),
                        fmt(x),
                        flist(vals),
                        fmt(o),
                        mpmath.nstr(o, 30),
                        fmt(lam),
                        None,
                    ]
                )
    ks = {k: str(kfac(v, 32)) for k, v in worst.items()}
    for r in rows:
        r[8] = ks[r[0]]
    notes.append(
        "largest straight-float error of the barycentric formula: "
        + ", ".join(f"{k} {v:.2f}" for k, v in worst.items())
        + " (units of eps * lam)"
    )
    return rows


# Adaptive construction fixtures.


def tols(kind_t: str) -> list[float]:
    """Return the tolerances for the target type."""
    return [2.0**-43, 2.0**-20] if kind_t == "f64" else [2.0**-19, 2.0**-10]


ADAPT_CASES = [  # name, a, b, cap
    ("const3", -1.0, 1.0, 33),
    ("line", 0.0, 4.0, 33),
    ("poly5", -1.0, 1.0, 65),
    ("exp", -1.0, 1.0, 129),
    ("exp", 0.0, 4.0, 129),
    ("osc", 0.0, 2.0, 257),
    ("nearpole", -1.0, 1.0, 513),
    ("runge", -1.0, 1.0, 1025),
    ("abs", -1.0, 1.0, 129),
]


def sizes_for(cap: int) -> list[int]:
    """Return the adaptive sample sizes up to cap."""
    out, n = [], 17
    while n <= min(cap, MAX_POINTS):
        out.append(n)
        n = 2 * n - 1
    return out


def threshold(vscale: float, tol: float, n: int, eps: float) -> float:
    """Return the adaptive coefficient threshold."""
    return vscale * max(tol, 8 * math.sqrt(n) * eps)


def adaptive_mp(
    name: str, interval: tuple[Scalar, Scalar], tol: float, cap: int, eps: float
) -> tuple[int | None, list[mpmath.mpf], float, float, list[float]]:
    """Apply the adaptive rule at oracle precision.

    Return (n_final or None, last coefficients, vscale, th, ratios).
    Each ratio is max_{k >= m/2} |c_k| / th for that size.
    """
    a, b = interval
    prev, ratios = False, []
    c, vs, th = [], 0.0, 0.0
    for n in sizes_for(cap):
        xs = nodes_mp("second", n)
        vals = [f_mp(name, map_mp(x, a, b)) for x in xs]
        c = dct_mp("second", vals)
        vs = float(max(abs(v) for v in vals))
        th = threshold(vs, tol, n, eps)
        m = n - 1
        r = max(abs(float(c[k])) for k in range((m + 1) // 2, n)) / th if th > 0 else 0.0
        ratios.append(r)
        ok = r <= 1
        if ok and prev:
            return n, c, vs, th, ratios
        prev = ok
    return None, c, vs, th, ratios


def adaptive_t(
    name: str, interval: tuple[Scalar, Scalar], tol: float, cap: int, kind_t: str
) -> tuple[int | None, np.ndarray | None]:
    """Apply the adaptive rule with straight float operations in the type."""
    a, b = interval
    dt, eps = DT[kind_t], EPS[kind_t]
    prev = False
    for n in sizes_for(cap):
        tt = map_t(nodes_t("second", n, dt), dt(a), dt(b), dt)
        v = f_t(name, tt, dt)
        c = dct_t("second", v, dt)
        vs = float(np.max(np.abs(v)))
        th = threshold(vs, tol, n, eps)
        m = n - 1
        ok = bool(np.all(np.abs(c[(m + 1) // 2 :].astype(np.float64)) <= th))
        if ok and prev:
            big = [k for k in range(n) if abs(float(c[k])) > th]
            ln = (max(big) + 1) if big else 1
            return n, c[:ln]
        prev = ok
    return None, None


def adaptive_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the adaptive fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows = []
    cases = [
        (name, a, b, cap)
        for name, a0, b0, cap in ADAPT_CASES
        for a, b in dense_intervals([(a0, b0)])
    ]
    for name, a, b, cap in cases:
        for tol in dense_grid(tols(kind_t), DENSITY):
            nf, c, vs, th, ratios = adaptive_mp(name, (a, b), tol, cap, eps)
            near = [r for r in ratios if 0.25 <= r <= 4]
            if near:
                notes.append(
                    f"{name} [{a}, {b}] tol={tol}: a size is within a factor 4 of the threshold "
                    f"(ratios {', '.join(f'{r:.2g}' for r in ratios)}); not in the file"
                )
                continue
            ts = [
                float(map_mp(mpf(x), a, b))
                for x in dense_grid([-1.0, -0.6, -0.1, 0.0, 0.35, 0.8, 1.0], DENSITY)
            ]
            ts = [rnd(t, kind_t) for t in ts]
            ft = [f_mp(name, mpf(t)) for t in ts]
            if nf is None:
                rows.append(
                    [
                        name,
                        fmt(a),
                        fmt(b),
                        fmt(tol),
                        str(cap),
                        "-",
                        "-",
                        "-",
                        flist(ts),
                        flist(ft),
                        "-",
                        "NoConvergence",
                    ]
                )
                continue
            lo = [k for k in range(nf) if abs(float(c[k])) > 4 * th]
            hi = [k for k in range(nf) if abs(float(c[k])) > th / 4]
            l_lo, l_hi = (max(lo) + 1 if lo else 1), (max(hi) + 1 if hi else 1)
            mid, half = mpf(a) / 2 + mpf(b) / 2, mpf(b) / 2 - mpf(a) / 2
            e_tr = 0.0
            for ln in range(l_lo, l_hi + 1):
                for t, f in zip(ts, ft, strict=True):
                    x = (mpf(t) - mid) / half
                    x = max(min(x, mpf(1)), mpf(-1))
                    e_tr = max(e_tr, abs(float(series_mp(c[:ln], x) - f)))
            nt, ct = adaptive_t(name, (a, b), tol, cap, kind_t)
            e_np = 0.0
            if ct is None or nt != nf or not (l_lo <= len(ct) <= l_hi):
                notes.append(
                    f"{name} [{a}, {b}] tol={tol}: the straight float run gives n={nt}, "
                    f"L={None if ct is None else len(ct)} (oracle n={nf}, L in [{l_lo}, {l_hi}])"
                )
            else:
                with np.errstate(all="ignore"):
                    xt = [
                        (dt(t) - (dt(0.5) * dt(a) + dt(0.5) * dt(b)))
                        / (dt(0.5) * dt(b) - dt(0.5) * dt(a))
                        for t in ts
                    ]
                    yt = clenshaw_t(ct, np.array(xt, dtype=dt), dt)
                e_np = max(abs(float(y) - float(f)) for y, f in zip(yt, ft, strict=True))
            bound = max(4 * e_tr, 4 * e_np, 32 * math.sqrt(nf) * eps * vs)
            rows.append(
                [
                    name,
                    fmt(a),
                    fmt(b),
                    fmt(tol),
                    str(cap),
                    str(nf),
                    str(l_lo),
                    str(l_hi),
                    flist(ts),
                    flist(ft),
                    fmt(bound),
                    "-",
                ]
            )
    # error rows: bad tol, short slices (the error column names the input)
    for tol, cap, work, err in (
        (0.0, 65, 65, "tol"),
        (1.0, 65, 65, "tol"),
        (math.nan, 65, 65, "tol"),
        (-1e-3, 65, 65, "tol"),
        (1e-3, 32, 65, "coeffs"),
        (1e-3, 65, 64, "work"),
    ):
        rows.append(
            [
                "exp",
                fmt(-1.0),
                fmt(1.0),
                fmt(tol) if not math.isnan(tol) else "nan",
                f"{cap}/{work}",
                "-",
                "-",
                "-",
                "-",
                "-",
                "-",
                err,
            ]
        )
    return rows


# ---------------------------------------------------------------- calculus.tsv


CALC_SETS = (
    [("mixed", n) for n in (1, 2, 5, 16, 50)]
    + [("decay", n) for n in (3, 16, 50)]
    + [("unit", n) for n in (1, 2, 7, 30)]
)
CALC_INTERVALS = [(-1.0, 1.0), (0.0, 4.0), (1000.0, 1001.0)]


def deriv_exact(c: Sequence[Scalar], half: Scalar) -> list[Fraction]:
    """Differentiate exact Chebyshev coefficients."""
    n = len(c)
    d = [Fraction(0)] * (n + 2)
    for k in range(n - 1, 0, -1):
        d[k - 1] = d[k + 1] + 2 * k * Fraction(c[k])
    d[0] /= 2
    return [v / half for v in d[: n - 1]] + [Fraction(0)]


def integ_exact(c: Sequence[Scalar], half: Scalar) -> list[Fraction]:
    """Integrate exact Chebyshev coefficients from the left end."""
    n = len(c)
    cc = [Fraction(v) for v in c] + [Fraction(0), Fraction(0)]
    out = [Fraction(0)] * (n + 1)
    for k in range(1, n + 1):
        out[k] = ((2 * cc[0] if k == 1 else cc[k - 1]) - cc[k + 1]) / (2 * k)
    out[0] = -sum((out[k] * (-1) ** k for k in range(1, n + 1)), Fraction(0))
    return [v * half for v in out]


def defint_exact(c: Sequence[Scalar], half: Scalar) -> Fraction:
    """Integrate exact Chebyshev coefficients over the interval."""
    return half * sum(Fraction(v) * Fraction(2, 1 - k * k) for k, v in enumerate(c) if k % 2 == 0)


def calc_t(op: str, c: Sequence[Scalar], half: Scalar, dt: Dtype) -> np.ndarray:
    """Apply a calculus operation in the target type."""
    c = np.asarray(c, dtype=dt)
    n = len(c)
    half = dt(half)
    if op == "derivative":
        d = np.zeros(n + 2, dtype=dt)
        for k in range(n - 1, 0, -1):
            d[k - 1] = d[k + 1] + dt(2 * k) * c[k]
        d[0] = d[0] * dt(0.5)
        return (d[:n] / half).astype(dt)
    if op == "integral":
        cc = np.concatenate([c, np.zeros(2, dtype=dt)])
        out = np.zeros(n + 1, dtype=dt)
        for k in range(1, n + 1):
            out[k] = ((dt(2) * cc[0] if k == 1 else cc[k - 1]) - cc[k + 1]) / dt(2 * k)
        s = dt(0)
        for k in range(1, n + 1):
            s = dt(s + (out[k] if k % 2 == 0 else -out[k]))
        out[0] = -s
        return (out * half).astype(dt)
    s = dt(0)
    for k in range(0, n, 2):
        s = dt(s + c[k] * (dt(2) / dt(1 - k * k)))
    return np.array([s * half], dtype=dt)


def check_calculus(pattern: str, exact: tuple, symbolic: tuple, half: Fraction) -> None:
    """Check exact calculus results against the independent power basis route."""
    dO, iO, qO = exact
    dS, iS, pw = symbolic
    n = len(dO)
    for k in range(n):
        if dO[k] != (dS[k] / half if k < len(dS) else 0):
            message = f"route S check failed: derivative {pattern} k={k}"
            raise SystemExit(message)
    for k in range(n + 1):
        if iO[k] != iS[k] * half:
            message = f"route S check failed: integral {pattern} k={k}"
            raise SystemExit(message)
    if qO != half * (sum(pw[i] / (i + 1) * (1 - (-1) ** (i + 1)) for i in range(len(pw)))):
        message = f"route S check failed: definite integral {pattern}"
        raise SystemExit(message)


def calc_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the calc fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], {"derivative": 0.0, "integral": 0.0, "definite_integral": 0.0}
    for pattern, n in dense_sets(CALC_SETS):
        c = coeff_set(pattern, n)
        for a, b in CALC_INTERVALS:
            half = Fraction(b) / 2 - Fraction(a) / 2
            # route S: sympy in the power basis
            pw = cheb_to_power(c)
            dp = [pw[i] * i for i in range(1, len(pw))] or [Fraction(0)]
            dS = power_to_cheb(dp) + [Fraction(0)] * n
            ip = [Fraction(0)] + [pw[i] / (i + 1) for i in range(len(pw))]
            ip[0] = -sum((ip[i] * (-1) ** i for i in range(len(ip))), Fraction(0))
            iS = power_to_cheb(ip)
            dO, iO, qO = deriv_exact(c, half), integ_exact(c, half), defint_exact(c, half)
            check_calculus(f"{pattern}{n}", (dO, iO, qO), (dS, iS, pw), half)
            # route X (coarse)
            if n > 1:
                xd = npc.chebder(np.array(c)) / float(half)
                if max(abs(float(xd[k]) - float(dO[k])) for k in range(n - 1)) > 1e-9 * (
                    1 + max(abs(float(v)) for v in dO)
                ):
                    notes.append(f"derivative {pattern}{n}: numpy chebder differs")
            csum = sum(abs(v) for v in c)
            units = {
                "derivative": eps * sum(k * k * abs(v) for k, v in enumerate(c)) / float(half),
                "integral": eps * float(half) * csum,
                "definite_integral": eps * float(half) * csum,
            }
            for op, o in (("derivative", dO), ("integral", iO), ("definite_integral", [qO])):
                y = calc_t(op, c, float(half), dt)
                unit = units[op] if units[op] > 0 else eps
                worst[op] = max(
                    worst[op], max(abs(float(y[k]) - float(o[k])) for k in range(len(o))) / unit
                )
                rows.append(
                    [
                        op,
                        f"{pattern}{n}",
                        fmt(a),
                        fmt(b),
                        flist(c),
                        flist(float(v) for v in o),
                        fmt(unit),
                        None,
                    ]
                )
    ks = {k: str(kfac(v, 16)) for k, v in worst.items()}
    for r in rows:
        r[7] = ks[r[0]]
    notes.append(
        "largest straight-float errors: " + ", ".join(f"{k} {v:.2f}" for k, v in worst.items())
    )
    return rows


# ---------------------------------------------------------------- algebra.tsv


ALG_PAIRS = [
    (("mixed", 1), ("decay", 1)),
    (("mixed", 5), ("decay", 3)),
    (("mixed", 16), ("decay", 16)),
    (("decay", 50), ("mixed", 7)),
    (("unit", 4), ("unit", 6)),
    (("mixed", 30), ("mixed", 30)),
]


def product_exact(a: Sequence[Scalar], b: Sequence[Scalar]) -> list[Fraction]:
    """Multiply exact Chebyshev coefficients."""
    out = [Fraction(0)] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            p = Fraction(x) * Fraction(y) / 2
            out[i + j] += p
            out[abs(i - j)] += p
    return out


def product_t(a: Sequence[Scalar], b: Sequence[Scalar], ln: int, dt: Dtype) -> np.ndarray:
    """Multiply and truncate coefficients in the target type."""
    out = np.zeros(ln, dtype=dt)
    a = np.asarray(a, dtype=dt)
    b = np.asarray(b, dtype=dt)
    for i in range(len(a)):
        for j in range(len(b)):
            p = dt(a[i] * b[j] * dt(0.5))
            if i + j < ln:
                out[i + j] = dt(out[i + j] + p)
            if abs(i - j) < ln:
                out[abs(i - j)] = dt(out[abs(i - j)] + p)
    return out


def alg_rows(kind_t: str, notes: list[str]) -> Rows:
    """Build the alg fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], 0.0
    pairs = [
        ((pa, na), (pb, nb))
        for (pa, na0), (pb, nb0) in ALG_PAIRS
        for na, nb in dense_pairs(na0, nb0)
    ]
    for (pa, na), (pb, nb) in dict.fromkeys(pairs):
        a, b = coeff_set(pa, na), coeff_set(pb, nb)
        ln = max(na, nb)
        add = [Fraction(a[k] if k < na else 0) + Fraction(b[k] if k < nb else 0) for k in range(ln)]
        rows.append(
            [
                "add",
                f"{pa}{na}+{pb}{nb}",
                flist(a),
                flist(b),
                str(ln),
                flist(float(v) for v in add),
                fmt(eps * max(abs(float(v)) for v in add) if any(add) else eps),
                "2",
            ]
        )
        full = product_exact(a, b)
        # route S: sympy product in the power basis
        pa_, pb_ = cheb_to_power(a), cheb_to_power(b)
        prod = [Fraction(0)] * (len(pa_) + len(pb_) - 1)
        for i, x in enumerate(pa_):
            for j, y in enumerate(pb_):
                prod[i + j] += x * y
        alt = power_to_cheb(prod)
        if alt != full[: len(alt)] or any(full[len(alt) :]):
            message = f"route S check failed: product {pa}{na} {pb}{nb}"
            raise SystemExit(message)
        xr = npc.chebmul(np.array(a), np.array(b))
        if max(abs(float(xr[k]) - float(full[k])) for k in range(len(xr))) > 1e-9 * (
            1 + sum(abs(v) for v in a) * sum(abs(v) for v in b)
        ):
            notes.append(f"product {pa}{na} {pb}{nb}: numpy chebmul differs")
        unit = eps * sum(abs(v) for v in a) * sum(abs(v) for v in b)
        for out_len in dense_grid(
            sorted({len(full), max(1, len(full) // 2), len(full) + 3, 1}), DENSITY
        ):
            o = [full[k] if k < len(full) else Fraction(0) for k in range(out_len)]
            y = product_t(a, b, out_len, dt)
            worst = max(worst, max(abs(float(y[k]) - float(o[k])) for k in range(out_len)) / unit)
            rows.append(
                [
                    "multiply",
                    f"{pa}{na}*{pb}{nb}",
                    flist(a),
                    flist(b),
                    str(out_len),
                    flist(float(v) for v in o),
                    fmt(unit),
                    None,
                ]
            )
    k = str(kfac(worst, 16))
    for r in rows:
        if r[7] is None:
            r[7] = k
    notes.append(
        f"largest straight-float error of the product: {worst:.2f} (units of eps * sum|a| * sum|b|)"
    )
    return rows


# ---------------------------------------------------------------- roots.tsv and eigen.tsv


def from_roots(rs: Sequence[Scalar], extra: Sequence[Scalar] | None = None) -> list[float]:
    """Build exact coefficients for dyadic roots and an optional power factor."""
    p = [Fraction(1)]
    for root in rs:
        r = Fraction(root)
        q = [Fraction(0)] * (len(p) + 1)
        for i, v in enumerate(p):
            q[i + 1] += v
            q[i] -= r * v
        p = q
    if extra:
        q = [Fraction(0)] * (len(p) + len(extra) - 1)
        for i, x in enumerate(p):
            for j, y in enumerate(extra):
                q[i + j] += x * Fraction(y)
        p = q
    return [float(v) for v in power_to_cheb(p)]


def exp_minus_two(kind_t: str) -> list[float]:
    """Return interpolant coefficients for exp minus two."""
    xs = nodes_mp("second", 17)
    vals = [mpmath.exp(map_mp(x, 0.0, 1.0)) - 2 for x in xs]
    return [rnd(float(v), kind_t) for v in dct_mp("second", vals)]


def root_sets(
    kind_t: str,
) -> list[tuple[str, list[float], list[tuple[float, float]], list[float] | None]]:
    """Return the root test cases for the target type."""
    return [
        ("lin", [0.25, 1.0], [(-1.0, 1.0), (0.0, 4.0)], [-0.25]),
        ("const", [3.0], [(-1.0, 1.0)], []),
        ("t5", coeff_set("unit", 6), [(-1.0, 1.0), (0.0, 4.0)], None),
        ("t20", coeff_set("unit", 21), [(-1.0, 1.0)], None),
        (
            "three",
            from_roots([-0.5, 0.25, 0.75]),
            [(-1.0, 1.0), (1000.0, 1001.0)],
            [-0.5, 0.25, 0.75],
        ),
        ("five", from_roots([-0.9, -0.3, 0.125, 0.25, 0.9375]), [(-1.0, 1.0)], None),
        ("close", from_roots([0.5, 0.5 + 2.0**-10]), [(-1.0, 1.0)], [0.5, 0.5 + 2.0**-10]),
        ("outside", from_roots([-0.25, 1.5]), [(-1.0, 1.0)], [-0.25]),
        ("complex", from_roots([0.3], [0.25, 0, 1]), [(-1.0, 1.0)], [0.3]),
        ("expm2", exp_minus_two(kind_t), [(0.0, 1.0)], None),
        ("mixed16", coeff_set("mixed", 16), [(-1.0, 1.0)], None),
    ]


def trim_degree(c: Sequence[Scalar], eps: float) -> int:
    """Return the last degree above the trim threshold."""
    mx = max(abs(v) for v in c)
    d = 0
    for k, v in enumerate(c):
        if abs(v) > eps * mx:
            d = k
    return d


def colleague(c: Sequence[Scalar], d: int) -> list[list[float]]:
    """Upper Hessenberg colleague matrix (the transpose form of the spec), as a list of rows."""
    h = [[0.0] * d for _ in range(d)]
    if d == 1:
        h[0][0] = -c[0] / c[1]
        return h
    h[1][0] = 1.0
    for k in range(1, d - 1):
        h[k - 1][k] = 0.5
        h[k + 1][k] = 0.5
    h[d - 2][d - 1] = 0.5
    for j in range(d):
        h[j][d - 1] -= c[j] / (2 * c[d])
    return h


def colleague_mp(c: Sequence[Scalar], d: int) -> mpmath.matrix:
    """Build the colleague matrix at oracle precision."""
    h = mpmath.zeros(d, d)
    if d == 1:
        h[0, 0] = -mpf(c[0]) / mpf(c[1])
        return h
    h[1, 0] = 1
    for k in range(1, d - 1):
        h[k - 1, k] = mpf(1) / 2
        h[k + 1, k] = mpf(1) / 2
    h[d - 2, d - 1] = mpf(1) / 2
    for j in range(d):
        h[j, d - 1] -= mpf(c[j]) / (2 * mpf(c[d]))
    return h


def real_roots_mp(c: Sequence[Scalar]) -> list[mpmath.mpf]:
    """Find real roots in [-1, 1] with mpmath.polyroots in the power basis."""
    pw = cheb_to_power([Fraction(v) for v in c])
    while len(pw) > 1 and pw[-1] == 0:
        pw.pop()
    if len(pw) == 1:
        return []
    rs = mpmath.polyroots(
        [mpf(v.numerator) / v.denominator for v in reversed(pw)], maxsteps=400, extraprec=400
    )
    out = [
        mpmath.re(r) for r in rs if abs(mpmath.im(r)) < mpf(10) ** -40 and -1 <= mpmath.re(r) <= 1
    ]
    return sorted(out)


def roots_rows(kind_t: str, notes: list[str], mats: list[tuple[str, np.ndarray]]) -> Rows:
    """Build the roots fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    rows, worst = [], 0.0
    for name, c0, intervals, known_roots in root_sets(kind_t):
        known = known_roots
        c = [rnd(v, kind_t) for v in c0]
        d = trim_degree(c, eps)
        rs = real_roots_mp(c)
        if name == "t5":
            known = sorted(-mpmath.cos(mpmath.pi * (2 * j + 1) / 10) for j in range(5))
        if name == "t20":
            known = sorted(-mpmath.cos(mpmath.pi * (2 * j + 1) / 40) for j in range(20))
        if known is not None and (
            len(known) != len(rs)
            or any(abs(mpf(x) - y) > 1e3 * eps for x, y in zip(known, rs, strict=True))
        ):
            message = f"route S check failed: roots {name}: {rs} vs {known}"
            raise SystemExit(message)
        csum = sum(abs(v) for v in c)
        dc = [float(v) for v in deriv_exact(c, Fraction(1))]
        conds = [csum / abs(float(series_mp(dc, r))) + 1 for r in rs]
        # tolerance measure: the colleague matrix in the type, numpy eigvals (LAPACK) in the type
        got = []
        if d >= 1:
            h = np.array(colleague(c, d), dtype=dt)
            ev = np.linalg.eigvals(h)
            tau = 8 * math.sqrt(eps)
            got = sorted(
                float(np.real(e))
                for e in ev
                if abs(float(np.imag(e))) <= tau and -1 - tau <= float(np.real(e)) <= 1 + tau
            )
            got = [min(1.0, max(-1.0, g)) for g in got]
            mats.append((f"colleague_{name}", h.astype(np.float64)))
        wset = 0.0
        if len(got) != len(rs):
            notes.append(
                f"roots {name}: the straight float run finds {len(got)} roots, the oracle {len(rs)}"
            )
        else:
            for g, r, cd in zip(got, rs, conds, strict=True):
                wset = max(wset, abs(g - float(r)) / (eps * cd))
        worst = max(worst, wset)
        kset = str(kfac(wset, 64))
        xr = npc.chebroots(np.array(c, dtype=np.float64)) if d >= 1 else []
        for a, b in dense_intervals(intervals):
            mid, half = mpf(a) / 2 + mpf(b) / 2, mpf(b) / 2 - mpf(a) / 2
            rt = [mid + half * r for r in rs]
            units = [eps * (float(half) * cd + abs(float(mid)) + float(half)) for cd in conds]
            rows.append(
                [
                    name,
                    fmt(a),
                    fmt(b),
                    flist(c),
                    str(d),
                    str(len(rs)),
                    flist(rt),
                    flist(units),
                    kset,
                    "-",
                ]
            )
        if (
            d >= 1
            and len(xr)
            and sum(1 for v in xr if abs(v.imag) < 1e-12 and -1 <= v.real <= 1) != len(rs)
        ):
            notes.append(f"roots {name}: numpy chebroots (float64) finds another count")
    # the zero series is an error
    rows.append(["zero", fmt(-1.0), fmt(1.0), flist([0.0, 0.0]), "0", "0", "-", "-", "-", "coeffs"])
    notes.append(
        "largest straight-float error of the colleague roots "
        f"(numpy eigvals in the type): {worst:.2f} "
        f"(units of eps * (sum|c| / |p'(r)| + 1))"
    )
    return rows


def lcg_matrix(n: int, seed: int, split: int | None = None) -> list[list[float]]:
    """Build a fixed Hessenberg test matrix."""
    s = seed
    h = [[0.0] * n for _ in range(n)]
    for i in range(n):
        for j in range(max(0, i - 1), n):
            s = (s * 1103515245 + 12345) % 2**31
            v = ((s >> 8) % 33 - 16) / 8
            if j == i - 1:
                v = v if v != 0 else 0.5
            h[i][j] = v
    if split is not None:
        h[split][split - 1] = 0.0
    return h


def error_ratio(error: float, unit: float) -> float:
    """Require an exact result when the tolerance unit is zero."""
    if unit == 0:
        if error != 0:
            message = "nonzero oracle error with a zero tolerance unit"
            raise SystemExit(message)
        return 0.0
    return error / unit


def eigen_rows(kind_t: str, _notes: list[str], mats: list[tuple[str, np.ndarray]]) -> Rows:
    """Build the eigen fixture rows."""
    dt, eps = DT[kind_t], EPS[kind_t]
    cases = [
        ("one", [[2.5]]),
        ("rotation", [[0.0, -1.0], [1.0, 0.0]]),
        ("hess4", lcg_matrix(4, 7)),
        ("hess8", lcg_matrix(8, 11)),
        ("hess16", lcg_matrix(16, 13)),
        ("hess32", lcg_matrix(32, 17)),
        ("split6", lcg_matrix(6, 19, split=3)),
        (
            "triangular5",
            [
                [float(i + 1) if i == j else (0.25 if j > i else 0.0) for j in range(5)]
                for i in range(5)
            ],
        ),
    ]
    cases += [(name, h.tolist()) for name, h in mats]
    if DENSITY > 1:
        # Diagonal shifts preserve the Hessenberg form. Every new matrix runs all routes.
        cases = [
            (
                name if shift == 0 else f"{name}_shift{shift}",
                [
                    [v + (shift if i == j else 0) for j, v in enumerate(row)]
                    for i, row in enumerate(h)
                ],
            )
            for name, h in cases
            for shift in dense_grid([0.0, 0.5], DENSITY)
        ]
    rows = []
    for name, h in cases:
        n = len(h)
        hr = [[rnd(v, kind_t) for v in row] for row in h]
        A = mpmath.matrix(hr)
        E, EL, ER = mpmath.eig(A, left=True, right=True)
        ev = list(E)
        conds = []
        for i in range(n):
            left = EL[i, :]
            r = ER[:, i]
            dot = mpmath.fsum(left[j] * r[j] for j in range(n))
            nl = mpmath.sqrt(mpmath.fsum(abs(left[j]) ** 2 for j in range(n)))
            nr = mpmath.sqrt(mpmath.fsum(abs(r[j]) ** 2 for j in range(n)))
            conds.append(float(nl * nr / abs(dot)))
        # route S: trace and determinant
        tr = mpmath.fsum(A[i, i] for i in range(n))
        check_close(
            f"eigen {name} trace", mpmath.re(mpmath.fsum(ev)), tr, n * max(abs(e) for e in ev)
        )
        det = mpmath.det(A)
        prod = mpmath.fprod(ev)
        if abs(prod - det) > mpf(10) ** (-(DPS - 25)) * (1 + mpmath.fprod(abs(e) for e in ev)):
            message = f"route S check failed: eigen {name} determinant"
            raise SystemExit(message)
        normf = float(mpmath.sqrt(mpmath.fsum(v * v for row in hr for v in row)))
        order = sorted(range(n), key=lambda i: (float(mpmath.re(ev[i])), float(mpmath.im(ev[i]))))
        with np.errstate(all="ignore"):
            got = list(np.linalg.eigvals(np.array(hr, dtype=dt)))
        worst = 0.0
        used = set()
        for i in order:
            best = min(
                (j for j in range(n) if j not in used),
                key=lambda j: abs(complex(got[j]) - complex(ev[i])),
            )
            used.add(best)
            worst = max(
                worst, error_ratio(abs(complex(got[best]) - complex(ev[i])), eps * normf * conds[i])
            )
        k = max(16 * n, pow2ceil(8 * worst))
        rows.append(
            [
                name,
                str(n),
                flist(chain.from_iterable(hr)),
                flist(mpmath.re(ev[i]) for i in order),
                flist(mpmath.im(ev[i]) for i in order),
                flist(eps * normf * conds[i] for i in order),
                str(k),
            ]
        )
    return rows


# ---------------------------------------------------------------- output


def write(path: str | Path, header: FixtureHeader, rows: Rows) -> tuple[str | Path, int]:
    """Write a fixture header and its data rows."""
    versions, what, columns, rules, notes = header
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        fh.write(f"# file: {what}; {len(rows)} rows\n")
        if DENSITY > 1:
            fh.write(f"# density: {DENSITY}\n")
        fh.write(f"# route O: mpmath at {DPS} digits (tools/oracle/funcs.py and gen_fixtures.py)\n")
        fh.writelines(f"# {r}\n" for r in rules)
        fh.writelines(f"# note: {note}\n" for note in notes)
        fh.write("\t".join(columns) + "\n")
        fh.writelines("\t".join(r) + "\n" for r in rows)
    print(f"{path}: {len(rows)} rows, {len(notes)} notes")
    return path, len(rows)


COMMON = (
    "eps = 2^-52 (f64 file) or 2^-23 (f32 file); inputs of the f32 file are rounded to f32 and the "
    "oracle is computed at the rounded inputs; values are the nearest binary64 value "
    "of the oracle; "
    "lists are comma separated; points are in rising order"
)
POINT_RULES = [
    COMMON,
    (
        "kind first: x_j = sin(pi (2j+1-n) / (2n)) = -cos(pi (2j+1) / (2n)); kind "
        "second: x_j = sin(pi (2j-m) / (2m)) "
        "= -cos(pi j / m), m = n-1 (n = 1: x_0 = 0); route S: the cosine form; "
        "w: the barycentric weight of the spec (second: (-1)^j, halved at both ends; "
        "first: (-1)^j sin(pi (2j+1) / (2n)))"
    ),
    (
        "check |y - x| <= k * eps and |y_w - w| <= k * eps; route P: y_j = -y_{n-1-j} "
        "exactly, the middle point "
        "of an odd n is 0 exactly, the second-kind ends are -1 and 1 exactly, rising order"
    ),
]
COEFF_RULES = [
    COMMON,
    (
        "values: f(t_j), t_j = mid + half x_j, x_j the points of the kind, mid = a/2 "
        "+ b/2, half = b/2 - a/2; "
        "coeffs: the exact Chebyshev coefficients of the interpolant of these values "
        "(mpmath cosine sums; route S: "
        "sympy for const3, line, poly5 and the closed form 2 I_k(half) e^mid with aliasing for exp)"
    ),
    (
        "vscale = max |values|; csum = sum |coeffs|; dscale = max_j |f'(t_j)| * "
        "max(|a|, |b|); the checks, with "
        "s = sqrt(n): values_to_coeffs of the rounded values |y_k - c_k| <= k_vc * "
        "eps * vscale * s; "
        "coeffs_to_values of the rounded coeffs |y_j - v_j| <= k_cv * eps * csum * s; "
        "a closure sampled by the "
        "crate (tests/common func) |y_k - c_k| <= k_f * eps * (vscale + dscale) * s"
    ),
    (
        "k_vc, k_cv, k_f: the smallest power of two >= 4 * (largest error of the "
        "straight float method in this type, "
        "numpy), at least 16; route X: numpy chebfit (float64) at the same points (a "
        "difference above 1e-6 * csum "
        "is a note)"
    ),
]
EVAL_RULES = [
    COMMON,
    (
        "set: mixedN c_k = ((37 k) mod 17 - 8) / 16; decayN c_k = (-1)^k / "
        "2^floor(k/2); unitN c = T_{N-1}; "
        "t in [a, b]; o = sum_k c_k T_k(x), x = (t - mid) / half, by mpmath.chebyt "
        "(route S: cos(k acos x))"
    ),
    (
        "csum = sum |c_k|; dterm = sum k^2 |c_k| * (|a| + |b|) / (b - a) (0 for [-1, "
        "1]: the map is exact there); "
        "check |y - o| <= k * eps * (csum + dterm); k: smallest power of two >= 4 * "
        "(largest error of a straight "
        "float Clenshaw sum, numpy), at least 16. Rows with a = -1, b = 1 are also "
        "replayed by eval_series(coeffs, t)"
    ),
]
INTERP_RULES = [
    COMMON,
    (
        "values: f at the exact points of the kind on [-1, 1] (n = len); o: the "
        "interpolant at x (Lagrange form "
        "at 60 digits; route S: the barycentric second form with the closed-form weights); lam = "
        "(sum_j |l_j(x)|) * max_j |f_j| (the Lebesgue function times the largest value)"
    ),
    (
        "check |y - o| <= k * eps * lam; k per kind: smallest power of two >= 4 * "
        "(largest error of the straight "
        "float barycentric second form, numpy, nodes and weights in the type), at least 32"
    ),
]
ADAPT_RULES = [
    COMMON,
    (
        "the rule of spec/from_fn_adaptive.yaml: sizes n = 17, 33, 65, ... <= "
        "min(cap, 4097); at each size the "
        "second-kind samples on [a, b], their coefficients, vscale = max |samples|, "
        "th = vscale * max(tol, "
        "8 sqrt(n) eps); resolved: every |c_k| with k >= n/2 (integer division of n) "
        "is <= th; done at the first "
        "size n where n and the size before it are resolved; L = 1 + the largest k "
        "with |c_k| > th (L = 1 if none)"
    ),
    (
        "n_final: the size where the rule stops (mpmath); L must be in [L_lo, L_hi] "
        "(L_lo: 1 + largest k with "
        "|c_k| > 4 th, L_hi: with |c_k| > th / 4, exact coefficients); ts, fts: check "
        "points and the oracle f; "
        "check |S(t) - f(t)| <= bound with S the returned series of length L; bound = "
        "max(4 * truncation error "
        "over L in [L_lo, L_hi], 4 * error of a straight float run of the rule, 32 "
        "sqrt(n_final) eps vscale)"
    ),
    (
        "a case where a size is within a factor 4 of th is not in the file (note). "
        "error: NoConvergence (the rule "
        "does not stop within cap), or the name of the bad input; cap column 'c/w': "
        "coeffs.len() c, work.len() w"
    ),
]
CALC_RULES = [
    COMMON,
    (
        "derivative: out has the length of coeffs, the last entry 0, scaled by 1 / "
        "half; integral: out has length "
        "N + 1, F(a) = 0, scaled by half; definite_integral: one value; o: exact "
        "rational results (route O: the "
        "recurrences in Fractions; route S: sympy in the power basis; they agree exactly)"
    ),
    (
        "unit: derivative eps * sum k^2 |c_k| / half; integral and definite eps * "
        "half * sum |c_k|; check "
        "|y_i - o_i| <= k * unit; k per operation: smallest power of two >= 4 * "
        "(largest error of the straight "
        "float recurrence, numpy), at least 16"
    ),
]
ALG_RULES = [
    COMMON,
    (
        "add: out_k = a_k + b_k (the shorter padded with 0), out_len = max(len a, len "
        "b), check |y - o| <= k * unit; "
        "multiply: the first out_len coefficients of the exact product (T_i T_j = "
        "(T_{i+j} + T_{|i-j|}) / 2, "
        "padded with 0); route S: sympy product in the power basis; unit eps * sum|a| * sum|b|"
    ),
    (
        "k for multiply: smallest power of two >= 4 * (largest error of the straight "
        "float double loop, numpy), at "
        "least 16"
    ),
]
ROOT_RULES = [
    COMMON,
    (
        "coeffs: the series on [a, b]; deg: the degree after the trim rule (largest k "
        "with |c_k| > eps max |c|); "
        "count: the number of real roots in [a, b]; roots: rising order, in t; "
        "oracle: mpmath.polyroots of the "
        "power form at 60 digits (route S: the constructed roots, T_n roots cos((2j+1) pi / 2n))"
    ),
    (
        "unit_i = eps * (half * (sum|c| / |p'(x_i)| + 1) + |mid| + half) (x_i the "
        "root in [-1, 1]); check count exact and |y_i - r_i| <= k * unit_i; "
        "k: smallest power of two >= 4 * (largest error of the colleague matrix with "
        "numpy eigvals in the type), "
        "at least 64, per set; error: '-' or the name of the bad input (the zero "
        "series names coeffs)"
    ),
]
EIGEN_RULES = [
    COMMON,
    (
        "h: the n x n upper Hessenberg matrix, row major; re, im: the eigenvalues "
        "(mpmath.eig) sorted by real part, "
        "then imaginary part; route S: their sum is the trace and their product the determinant"
    ),
    (
        "unit_i = eps * |h|_F * cond_i (cond_i = |l_i| |r_i| / |l_i^H r_i|, left and "
        "right eigenvectors); check: "
        "match each computed eigenvalue to the nearest unused oracle eigenvalue and "
        "|y - lambda_i| <= k * unit_i; "
        "k per matrix: the largest of 16 n and the smallest power of two >= 8 * "
        "(largest error of numpy eigvals "
        "(LAPACK) in the type)"
    ),
]


def sha256(path: str | Path) -> str:
    """Return the SHA-256 digest of a file."""
    with Path(path).open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    """Parse options and reject output that aliases fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args(argv)
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1:
        if args.out is None:
            ap.error("--out is required when --density is greater than 1")
        protected = Path(__file__).resolve().parents[2] / "tests/fixtures"
        destination = Path(args.out).resolve()
        if destination.is_relative_to(protected):
            ap.error("dense output must be outside tests/fixtures")
        if destination.is_dir():
            originals = list(protected.iterdir())
            for original in protected.iterdir():
                path = destination / original.name
                if (path.exists() or path.is_symlink()) and (
                    path.resolve().is_relative_to(protected)
                    or (path.exists() and any(path.samefile(original) for original in originals))
                ):
                    ap.error("dense output must not alias a fixture file")
    args.out = args.out or "tests/fixtures"
    return args


def main(args: argparse.Namespace) -> None:
    """Generate all fixture groups and their manifest."""
    Path(args.out).mkdir(parents=True, exist_ok=True)
    warnings.simplefilter("ignore")
    mpmath.mp.dps = DPS
    t0 = time.time()
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"sympy {sympy.__version__}; date {args.date}"
    )
    files = []
    for kind in ("f64", "f32"):
        suf = "" if kind == "f64" else "_f32"

        def out(name: str, suf: str = suf) -> Path:
            return Path(args.out) / f"{name}{suf}.tsv"

        notes = []
        rows = points_rows(kind, notes)
        files.append(
            write(
                out("points"),
                FixtureHeader(
                    versions,
                    f"{kind} Chebyshev points and barycentric weights",
                    ["kind", "n", "j", "x", "w", "k"],
                    POINT_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = coeff_rows(kind, notes)
        files.append(
            write(
                out("coeffs"),
                FixtureHeader(
                    versions,
                    f"{kind} values and Chebyshev coefficients",
                    [
                        "function",
                        "a",
                        "b",
                        "kind",
                        "n",
                        "values",
                        "coeffs",
                        "vscale",
                        "csum",
                        "dscale",
                        "k_vc",
                        "k_cv",
                        "k_f",
                    ],
                    COEFF_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = eval_rows(kind, notes)
        files.append(
            write(
                out("eval"),
                FixtureHeader(
                    versions,
                    f"{kind} Clenshaw sums",
                    ["set", "a", "b", "t", "coeffs", "o", "o_dec", "csum", "dterm", "k"],
                    EVAL_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = interp_rows(kind, notes)
        files.append(
            write(
                out("interp"),
                FixtureHeader(
                    versions,
                    f"{kind} barycentric interpolation",
                    ["kind", "function", "n", "x", "values", "o", "o_dec", "lam", "k"],
                    INTERP_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = adaptive_rows(kind, notes)
        files.append(
            write(
                out("adaptive"),
                FixtureHeader(
                    versions,
                    f"{kind} adaptive construction",
                    [
                        "function",
                        "a",
                        "b",
                        "tol",
                        "cap",
                        "n_final",
                        "l_lo",
                        "l_hi",
                        "ts",
                        "fts",
                        "bound",
                        "error",
                    ],
                    ADAPT_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = calc_rows(kind, notes)
        files.append(
            write(
                out("calculus"),
                FixtureHeader(
                    versions,
                    f"{kind} derivative and integrals",
                    ["op", "set", "a", "b", "coeffs", "o", "unit", "k"],
                    CALC_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes = []
        rows = alg_rows(kind, notes)
        files.append(
            write(
                out("algebra"),
                FixtureHeader(
                    versions,
                    f"{kind} sum and product of series",
                    ["op", "set", "a", "b", "out_len", "o", "unit", "k"],
                    ALG_RULES,
                    notes,
                ),
                rows,
            )
        )
        notes, mats = [], []
        rows = roots_rows(kind, notes, mats)
        files.append(
            write(
                out("roots"),
                FixtureHeader(
                    versions,
                    f"{kind} real roots of series",
                    ["set", "a", "b", "coeffs", "deg", "count", "roots", "units", "k", "error"],
                    ROOT_RULES,
                    notes,
                ),
                rows,
            )
        )
        rows = eigen_rows(kind, [], mats)
        files.append(
            write(
                out("eigen"),
                FixtureHeader(
                    versions,
                    f"{kind} eigenvalues of upper Hessenberg matrices",
                    ["matrix", "n", "h", "re", "im", "units", "k"],
                    EIGEN_RULES,
                    [],
                ),
                rows,
            )
        )
        print(f"{kind}: {time.time() - t0:.1f} s")
    write_manifest(files, args.out)


def write_manifest(files: list[tuple[str | Path, int]], out_dir: str | Path) -> None:
    """Write the manifest of fixture files and generator sources."""
    here = Path(__file__).resolve().parent
    tracked = [*files, (here / "funcs.py", 0), (Path(__file__).resolve(), 0)]
    root = here.parent.parent
    with (Path(out_dir) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py.\n"
        )
        fh.writelines(
            f"{sha256(path)}  {n}  {os.path.relpath(Path(path).resolve(), root)}\n"
            for path, n in tracked
        )


if __name__ == "__main__":
    arguments = parse_args()
    DENSITY = arguments.density
    main(arguments)
