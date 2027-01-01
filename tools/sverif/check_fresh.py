"""Check fresh O rows with independent NumPy float64 formulas (coarse route X).

Run: python3 tools/sverif/check_fresh.py
The f32 inputs in the TSV are already rounded. This check does not call the crate.
The bound is 4 double eps for points and 16 double eps times the stored scale
for sums, integrals and products. It checks the existing five-name stream only.
"""

from pathlib import Path

import numpy as np
from numpy.polynomial import chebyshev as ch

ROOT = Path(__file__).resolve().parents[2]


def check() -> None:
    """Check every O row and report the largest error divided by its route-X bound."""
    count = 0
    worst = 0.0
    names: set[str] = set()
    for line in (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines():
        if line.startswith(("#", "fn\t")):
            continue
        name, _, length, a, b, x, coeffs, other, oracle, scale, _ = line.split("\t")
        n, lo, hi, query = int(length), float(a), float(b), float(x)
        c = [] if not coeffs else list(map(float, coeffs.split(",")))
        c2 = [] if not other else list(map(float, other.split(",")))
        bound = 16 * float(np.finfo(np.float64).eps) * float(scale)
        if name.startswith("chebyshev_points"):
            nodes = ch.chebpts1(n) if name.endswith("first") else ch.chebpts2(n)
            actual = float(nodes[int(query)])
            bound = 4 * float(np.finfo(np.float64).eps)
        elif name == "eval_series_on":
            actual = float(ch.chebval((query - (lo / 2 + hi / 2)) / (hi / 2 - lo / 2), c))
        elif name == "definite_integral":
            primitive = ch.chebint(c)
            actual = float(
                (hi / 2 - lo / 2) * (ch.chebval(1, primitive) - ch.chebval(-1, primitive))
            )
        elif name == "series_multiply":
            actual = float(ch.chebmul(c, c2)[int(query)])
        else:
            message = f"unknown fresh routine: {name}"
            raise AssertionError(message)
        error = abs(actual - float(oracle))
        assert error <= bound, (name, actual, oracle, bound)
        worst = max(worst, error / bound)
        names.add(name)
        count += 1
    assert count == 286, count
    assert len(names) == 5, names
    print(f"fresh route X: {count} rows, 5 names, largest error/bound {worst:.6f}")


if __name__ == "__main__":
    check()
