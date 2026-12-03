# Copyright (c) 2026 Kevin J. Rice
"""Run the C example through the Python package."""

import sys

import ricemath_cheb as rc


def exponential(t: float) -> float:
    """Evaluate exp(t) on [0, 1] with its convergent power series."""
    numerator, denominator = t.as_integer_ratio()
    p, q = 1, 1
    for k in range(24, 0, -1):
        p, q = q * k * denominator + p * numerator, q * k * denominator
    return p / q


coeffs = [0.0] * 65
work = [0.0] * 65
length = rc.from_fn_adaptive(exponential, (0.0, 1.0), 1e-14, coeffs, work)
sys.stdout.write(f"adaptive: 0 {length}\n")
sys.stdout.write(f"value: {rc.eval_series_on((0.0, 1.0), coeffs[:length], 0.5):.17g}\n")
sys.stdout.write(f"integral: {rc.definite_integral((0.0, 1.0), coeffs[:length]):.17g}\n")
roots = [0.0] * 2
count = rc.roots((-1.0, 1.0), [-0.5, 0.0, 1.0], roots, work)
sys.stdout.write(f"roots: {count}" + "".join(f" {x:.17g}" for x in roots[:count]) + "\n")
points = [0.0] * 5
rc.chebyshev_points_second_f32(points)
sys.stdout.write("points:" + "".join(f" {x:.9g}" for x in points) + "\n")
try:
    rc.eval_series([], 0.0)
except rc.ChebError as error:
    sys.stdout.write(
        f"error: {error.status} {error.kind_name} {error.position} (kind {error.kind})\n"
    )
    sys.stdout.write(f"field: {error.name}\n")
