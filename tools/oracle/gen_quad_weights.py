"""Generate quadrature weights from Lagrange integrals, without crate code."""
import argparse
import datetime as dt
import platform
from pathlib import Path

import mpmath as mp
import numpy as np


def oracle(n: int, *, first: bool) -> list[mp.mpf]:
    """Integrate each cardinal polynomial at 60 digits (route O)."""
    nodes = [mp.mpf(0)] if n == 1 else [
        -mp.cos(mp.pi * ((2*j+1)/(mp.mpf(2)*n) if first else mp.mpf(j)/(n-1)))
        for j in range(n)]
    return [mp.quad(lambda t, node=node, j=j: mp.fprod((t-x)/(node-x) for k, x in enumerate(nodes)
                                     if k != j), [-1, 1], method="gauss-legendre")
            for j, node in enumerate(nodes)]
def mirror(n: int, dtype: type[np.float32] | type[np.float64], *, first: bool) -> np.ndarray:
    """Typed direct transpose sum; used only to set k before crate tests."""
    d = n if first else max(1, n-1)
    j = np.arange(n)
    s = np.ones(n, dtype=dtype)
    for k in range(2, n, 2):
        r = (k*(2*j+1)) % (4*n) if first else (k*j) % (2*d)
        angle = dtype(np.pi)*r.astype(dtype)/dtype(2*n if first else d)
        term = dtype(2)/(dtype(1)-dtype(k)*dtype(k))
        s += term*np.cos(angle)*dtype(0.5 if not first and k == n-1 else 1)
    out = s*dtype(2)/dtype(d)
    if not first and n > 1:
        out[[0, -1]] *= dtype(0.5)
    return out
def main() -> None:
    """Write both precision files after independent checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    rows = {suffix: [] for suffix in ("", "_f32")}
    for n in [*range(1, 34), 64, 129]:
        values = []
        for first in (False, True):
            o = list(map(float, oracle(n, first=first)))
            x = np.array([0.0]) if n == 1 else -np.cos(np.pi*(
                (np.arange(n)+0.5)/n if first else np.arange(n)/(n-1)))
            moments = np.array([2/(1-k*k) if k % 2 == 0 else 0 for k in range(n)])
            check = np.linalg.solve(np.polynomial.chebyshev.chebvander(x, n-1).T, moments)
            assert max(abs(check-np.array(o))) <= 1e-10, "route X disagrees"
            values.extend([o, check])
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            eps = float(np.finfo(dtype).eps)
            error = max(abs(float(a)-b)/eps
                        for first, o in zip((False, True), values[::2], strict=True)
                        for a, b in zip(mirror(n, dtype, first=first), o, strict=True))
            factor = 2**max(4, int(np.ceil(np.log2(max(1, 4*error)))))
            fields = ["clenshaw_curtis_weights", str(n)] + [
                ",".join(str(float(dtype(v))) for v in column) for column in values]
            rows[suffix].append("\t".join([*fields, str(eps), str(factor)]))
    for suffix, lines in rows.items():
        lines.extend(f"clenshaw_curtis_weights\t{n}\t{error}\t-\t-\t-\t0\t0"
                     for n, error in ((0, "EmptySlice:out"), (4098, "TooLarge:out")))
        header = (f"# tools/oracle/gen_quad_weights.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; sympy not used; "
                  f"date {args.date}; precision 60 dps; "
                  "O: Lagrange mp.quad; X: numpy moment solve\n"
                  "# columns: key n CC_O CC_X Fejer_O Fejer_X unit=eps k; bound=k*eps; "
                  "k power of two >=16 and >=4*typed mirror error/eps; f32 rounded f64\n")
        (Path(__file__).resolve().parents[2]/"tests"/"data"/f"quad_weights{suffix}.tsv").write_text(
            header+"\n".join(lines)+"\n", encoding="utf-8")
if __name__ == "__main__":
    main()
