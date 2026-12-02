"""Generate interval extrema from independent high precision and numpy routes."""
import argparse
import datetime as dt
import platform
from importlib import import_module
from pathlib import Path

import numpy as np
from numpy.polynomial import chebyshev as ch

# Optional oracle dependency; use the same import pattern as gen_fixtures.py.
mp = import_module("mpmath")


def oracle(c: list, a, b) -> list:
    """Form power coefficients by the defining recurrence, then find stationary roots."""
    n = len(c)
    previous, current, power = [mp.mpf(1)], [mp.mpf(0), mp.mpf(1)], [mp.mpf(0)] * n
    power[0] = c[0]
    for k in range(1, n):
        for j, value in enumerate(current):
            power[j] += c[k] * value
        following = [mp.mpf(0)] + [2 * value for value in current]
        for j, value in enumerate(previous):
            following[j] -= value
        previous, current = current, following
    derivative = [k * power[k] for k in range(1, n)]
    pure = n > 2 and all(value == 0 for value in c[:-1])
    seeds = [mp.cos(mp.pi * k / (n - 1)) for k in range(1, n - 1)] if pure else None
    stationary = mp.polyroots(derivative[::-1], maxsteps=1000, extraprec=250,
                              roots_init=seeds) if n > 2 else []
    candidates = [-mp.mpf(1), mp.mpf(1)] + [mp.re(x) for x in stationary
                  if abs(mp.im(x)) < mp.mpf("1e-35") and -1 < mp.re(x) < 1]
    values = [(mp.polyval(power[::-1], x), (a + b + (b - a) * x) / 2)
              for x in sorted(candidates)]
    low, high = min(v for v, _ in values), max(v for v, _ in values)
    return [min(t for v, t in values if abs(v - low) < mp.mpf("1e-35")), low,
            min(t for v, t in values if abs(v - high) < mp.mpf("1e-35")), high]


@mp.workdps(60)
def main() -> None:
    """Write rounded inputs, reference values, bounds, and input error cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        for a, b in ((-1, 1), (0, 10)):
            for degree in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 16, 20, 30, 40):
                c = [0.] * degree + [1.]
                if 2 <= degree <= 7:
                    c = [float(dtype(((k * 7 + degree) % 13 - 6) / 11))
                         for k in range(degree + 1)]
                c[-1] = c[-1] or 1.
                o = list(map(float, oracle(list(map(mp.mpf, c)), mp.mpf(a), mp.mpf(b))))
                dc = ch.chebder(c)
                r = ch.chebroots(dc) if degree > 1 else []
                x = np.r_[-1., 1., [z.real for z in r if abs(z.imag) < 1e-10 and abs(z.real) < 1]]
                v = ch.chebval(x, c)
                grid = ch.chebval(np.linspace(-1, 1, 100_001), c)
                low, high = min(v.min(), grid.min()), max(v.max(), grid.max())
                scale = max(1., sum(map(abs, c)))
                if max(abs(o[1] - low), abs(o[3] - high)) > 1e-9 * scale:
                    continue
                mirror = [a + (b - a) * (x[v.argmin()] + 1) / 2, low,
                          a + (b - a) * (x[v.argmax()] + 1) / 2, high]
                fields = ["series_extrema", str(a), str(b), ",".join(map(str, c)),
                          str(len(c) + degree * degree + 2 * degree), ",".join(map(str, o)),
                          ",".join(map(str, mirror)), str(64 * np.finfo(dtype).eps * scale),
                          str(8 * np.sqrt(np.finfo(dtype).eps) * (b - a)), str(2 <= degree <= 7)]
                rows.append("\t".join(fields))
        for c, work, error in (("", 0, "EmptySlice:coeffs"), ("nan", 0, "InvalidInput:coeffs"),
                               ("inf", 0, "InvalidInput:coeffs"), ("0", 0, "SliceTooShort:work"),
                               (",".join(["0"] * 257 + ["1"]), 0, "TooLarge:coeffs"),
                               ("0,0,1", 10, "SliceTooShort:work")):
            rows.append(f"series_extrema\t-1\t1\t{c}\t{work}\t{error}\t-\t0\t0\tFalse")
        header = (f"# generator: tools/oracle/gen_extrema.py 1.0; "
                  f"Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  "sympy not used (not installed); "
                  f"date {date}; precision 60 digits\n"
                  "# O: power-basis derivative polyroots, high precision values; "
                  "X: numpy roots and 100001 grid points\n"
                  "# value bound: 64 eps max(1,sum|c|); "
                  "position: 8 sqrt(eps) (b-a), unique simple extrema only\n"
                  "# columns: op a b coeffs work O X value_bound position_bound check_position\n")
        path = Path(__file__).resolve().parents[2] / "tests" / "data" / f"extrema{suffix}.tsv"
        path.write_text(
            header + "\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
