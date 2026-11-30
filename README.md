# ricemath-cheb

Chebyshev technology in Rust for `f32` and `f64`: Chebyshev points of the first and second kind, values to
coefficients and back, Clenshaw evaluation, barycentric interpolation, construction of a series from a
function (fixed length and adaptive), derivative and integrals, sum and product of series, and the real
roots of a series by the colleague matrix. `no_std`, no allocation (the caller gives the slices), no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the points, the transforms and Clenshaw evaluation, the oracle
fixtures of every planned routine and the gate. The SkyBuild factory writes the other routines row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every routine is checked against an mpmath oracle at 60 digits, against a second calculation (sympy exact
rationals or closed forms), against numpy as a coarse float64 check, and by properties (symmetry of the
points, the round trip of the transforms, `T_n(cos s) = cos(n s)`, exact values at the nodes).

A series is a slice of coefficients `c_0..c_{N-1}`. On an interval `[a, b]` it is the function
`p(t) = sum_k c_k T_k(x)` with `x = (t - mid) / half`, `mid = a/2 + b/2`, `half = b/2 - a/2`. Lengths are
limited to `MAX_LEN = 4097` (the transforms are direct `O(n^2)` sums).

## Routines

The release row fills this table (routine, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
