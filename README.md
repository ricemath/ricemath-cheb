# ricemath-cheb

Chebyshev technology in Rust for `f32` and `f64`: Chebyshev points of the first and second kind, values to
coefficients and back, Clenshaw evaluation, barycentric interpolation, construction of a series from a
function (fixed length and adaptive), derivative and integrals, sum and product of series, and the real
roots of a series by the colleague matrix. `no_std`, no allocation (the caller gives the slices), no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

Release 0.1 is ready for the owner to publish. Nothing is on crates.io yet. The crate keeps
`publish = false`. See the [release checklist](docs/release-checklist-0.1.md) for the owner steps.

Every routine is checked against an mpmath oracle at 60 digits, against a second calculation (sympy exact
rationals or closed forms), against numpy as a coarse float64 check, and by properties (symmetry of the
points, the round trip of the transforms, `T_n(cos s) = cos(n s)`, exact values at the nodes).

A series is a slice of coefficients `c_0..c_{N-1}`. On an interval `[a, b]` it is the function
`p(t) = sum_k c_k T_k(x)` with `x = (t - mid) / half`, `mid = a/2 + b/2`, `half = b/2 - a/2`. Lengths are
limited to `MAX_LEN = 4097` (the transforms are direct `O(n^2)` sums).

## Routines

The ranges below are short forms of `range_note` in `spec/`. `MAX_LEN = 4097` and
`MAX_ORDER = 256`. See each spec for the full input and error rules.

The last two columns give the largest measured route O error from
[`docs/validation-report.json`](docs/validation-report.json). Each value is the absolute error divided
by its fixture bound. A value at most 1 passes. These are measured fixture results, not error guarantees
for all inputs. Route O uses mpmath at 60 digits.

| Routine | Module | Stated range | f64 route O (bound units) | f32 route O (bound units) |
|---|---|---|---:|---:|
| `chebyshev_points_first` | `points` | 1 <= n <= 4097 | 1.250e-01 | 1.624e-01 |
| `chebyshev_points_second` | `points` | 1 <= n <= 4097 | 1.250e-01 | 1.507e-01 |
| `values_to_coeffs` | `transform` | 1 <= n <= 4097; finite inputs; equal slice lengths | 1.516e-02 | 1.634e-02 |
| `coeffs_to_values` | `transform` | 1 <= n <= 4097; finite inputs; equal slice lengths | 5.440e-02 | 5.635e-02 |
| `values_first_to_coeffs` | `transform` | 1 <= n <= 4097; finite inputs; equal slice lengths | 2.946e-02 | 7.443e-02 |
| `coeffs_to_values_first` | `transform` | 1 <= n <= 4097; finite inputs; equal slice lengths | 3.288e-02 | 2.981e-02 |
| `eval_series` | `clenshaw` | 1 <= N <= 4097; finite inputs; accuracy on [-1, 1] in unit coordinates | 2.129e-01 | 1.740e-01 |
| `eval_series_on` | `clenshaw` | 1 <= N <= 4097; finite inputs; accuracy on [-1, 1] in unit coordinates | 2.129e-01 | 1.740e-01 |
| `barycentric_weights_second` | `barycentric` | 1 <= n <= 4097 | 0.000e+00 | 0.000e+00 |
| `barycentric_weights_first` | `barycentric` | 1 <= n <= 4097 | 6.094e-01 | 6.723e-01 |
| `barycentric_eval` | `barycentric` | 1 <= n <= 4097; finite inputs; accuracy on [-1, 1] | 5.843e-02 | 2.496e-02 |
| `barycentric_eval_first` | `barycentric` | 1 <= n <= 4097; finite inputs; accuracy on [-1, 1] | 2.814e-02 | 3.285e-02 |
| `from_fn` | `construct` | 1 <= n <= 4097; work length >= n; finite samples | 8.211e-03 | 1.390e-02 |
| `from_fn_adaptive` | `adaptive` | Finite 0 < tol < 1; coefficient capacity >= 33; work holds largest size; finite samples; may return NoConvergence | 2.500e-01 | 2.499e-01 |
| `derivative` | `calculus` | 1 <= N <= 4097; finite coefficients; output length N | 0.000e+00 | 5.388e-03 |
| `integral` | `calculus` | 1 <= N <= 4097; finite coefficients; output length N + 1 | 1.563e-02 | 9.594e-03 |
| `definite_integral` | `calculus` | 1 <= N <= 4097; finite coefficients | 7.576e-03 | 2.000e-02 |
| `series_add` | `algebra` | 1 <= input lengths <= 4097; finite inputs; output length = larger input length | 0.000e+00 | 0.000e+00 |
| `series_multiply` | `algebra` | 1 <= input and output lengths <= 4097; finite inputs | 0.000e+00 | 0.000e+00 |
| `hessenberg_eigenvalues` | `eigen` | 1 <= n <= 256; finite h; h length n*n; re and im lengths n | 3.276e-02 | 1.096e-02 |
| `roots` | `roots` | 1 <= N <= 4097; finite nonzero series; degree d <= 256; output length >= d; work length >= d*d + 2*d; no double-root promise | 1.418e-03 | 4.167e-03 |

## C library

The C library `capi/` gives every routine to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The WebAssembly module gives every routine to JavaScript with the bits of the Rust result.
Callbacks are plain JavaScript functions. The wrapper is not published; see [docs/wasm.md](docs/wasm.md).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
