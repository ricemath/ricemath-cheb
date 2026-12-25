"""Generate reference values of the minimax polynomial (Remez method) with mpmath.

Route O: a Remez iteration in the Chebyshev basis with a dense linear solve and a golden
section search for the extreme points, at 50 digits. It shares no code with the crate.
Route S: closed forms (x^(n+1) on [-1, 1]: error 2^-n; |x| with degree 2: error 1/8).
"""
import argparse
import datetime as dt
import platform
from importlib import import_module
from pathlib import Path

mp = import_module("mpmath")

FUNCS = {
    "exp": (mp.exp, lambda x: mp.mpf(1)),
    "exp_rel": (mp.exp, lambda x: mp.exp(-x)),
    "sin": (mp.sin, lambda x: mp.mpf(1)),
}


def chebyshev(k, x):
    """T_k(x) by the recurrence."""
    a, b = mp.mpf(1), x
    if k == 0:
        return a
    for _ in range(k - 1):
        a, b = b, 2 * x * b - a
    return b


def _refine(err, grid, vals, start, k):
    """Extreme point of the error inside one run of equal sign (golden section)."""
    j = max(range(start, k), key=lambda i: abs(vals[i]))
    if not 0 < j < len(grid) - 1:
        return grid[j]
    lo, hi = grid[j - 1], grid[j + 1]
    s = 1 if vals[j] > 0 else -1
    r = (mp.sqrt(5) - 1) / 2
    for _ in range(130):
        c, d = hi - r * (hi - lo), lo + r * (hi - lo)
        if s * err(c) > s * err(d):
            hi = d
        else:
            lo = c
    return (lo + hi) / 2


def _extremes(err, m):
    """Local extreme points of the error, one per run of equal sign, as (x, error)."""
    grid = sorted(-mp.cos(mp.pi * k / (12 * m)) for k in range(12 * m + 1))
    vals = [err(x) for x in grid]
    runs, start = [], 0
    for k in range(1, len(grid) + 1):
        if k == len(grid) or (vals[k] < 0) != (vals[start] < 0):
            x = _refine(err, grid, vals, start, k)
            runs.append((x, err(x)))
            start = k
    while len(runs) > m:
        runs.pop(0 if abs(runs[0][1]) < abs(runs[-1][1]) else -1)
    return runs


def remez(f, w, a, b, n):
    """Return (E, coefficients) of the minimax polynomial of degree n on [a, b]."""
    m = n + 2
    xs = [-mp.cos(mp.pi * i / (m - 1)) for i in range(m)]

    def t_of(x):
        return (a + b) / 2 + (b - a) / 2 * x

    for _ in range(60):
        rows = [[chebyshev(k, x) for k in range(n + 1)] + [(-1) ** i / w(t_of(x))]
                for i, x in enumerate(xs)]
        sol = mp.lu_solve(mp.matrix(rows), mp.matrix([f(t_of(x)) for x in xs]))
        coeffs, lev = [sol[k] for k in range(n + 1)], sol[n + 1]

        def err(x, coeffs=coeffs):
            p = sum(c * chebyshev(k, x) for k, c in enumerate(coeffs))
            return w(t_of(x)) * (p - f(t_of(x)))

        runs = _extremes(err, m)
        top = max(abs(e) for _, e in runs)
        if len(runs) == m and top - abs(lev) < mp.mpf(10) ** -30 * abs(lev):
            return abs(lev), coeffs
        xs = [x for x, _ in runs]
    raise RuntimeError("no convergence")


@mp.workdps(45)
def main() -> None:
    """Write tests/data/remez.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    date = parser.parse_args().date
    rows = []

    def add(name, a, b, n, e, coeffs):
        rows.append("\t".join([name, a, b, str(n), mp.nstr(e, 30),
                               ",".join(mp.nstr(c, 30) for c in coeffs)]))

    for n in range(1, 13):
        e, c = remez(*FUNCS["exp"], mp.mpf(-1), mp.mpf(1), n)
        add("exp", "-1", "1", n, e, c)
    for n in (1, 2, 3, 4):
        e, c = remez(*FUNCS["exp_rel"], mp.mpf(0), mp.mpf(1), n)
        add("exp_rel", "0", "1", n, e, c)
    for n in (3, 6, 9):
        e, c = remez(*FUNCS["sin"], mp.mpf(0), mp.pi / 2, n)
        add("sin", "0", "pi/2", n, e, c)
    # route S: x^(n+1) on [-1, 1] has the error 2^-n; |x| with degree 2 has the error 1/8
    for n in range(9):
        add("monomial", "-1", "1", n, mp.mpf(2) ** -n, [])
    add("abs", "-1", "1", 2, mp.mpf(1) / 8, [mp.mpf(1) / 8 + mp.mpf(1) / 2, 0, mp.mpf(1) / 2])
    header = (f"# generator: tools/oracle/gen_remez.py 1.0; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy not used; sympy not used; date {date}; "
              "precision 45 digits\n"
              "# O: Remez iteration in the Chebyshev basis (dense solve, golden section); "
              "S: closed forms (monomial, abs)\n"
              "# columns: name a b degree E coeffs (Chebyshev coefficients on [a, b]; "
              "empty when the row checks E only)\n")
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / "remez.tsv"
    path.write_text(header + "\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
