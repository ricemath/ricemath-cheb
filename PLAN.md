# PLAN: ricemath-cheb

Status 2026-11-30: all rows of release 0.1 are done. The owner publishes. Nothing is published yet.
The crate keeps `publish = false`. See `docs/release-checklist-0.1.md` for the owner steps.
A row key below is written by its tail (the service adds the project prefix `CHEB-`).
Plan source: the owner's `ricemathplan` directory (domains/num-numerics-core.md row NUM-6;
14-citations-and-validation.md; 10-catalog-strategy.md).

## Scope of release 0.1

Chebyshev technology for `f32` and `f64` (plan row NUM-6, "chebfun-like"):

- Chebyshev points of the first kind and of the second kind (seed).
- Values at the points to Chebyshev coefficients and back, for both kinds (seed).
- Clenshaw evaluation of a series on `[-1, 1]` and on an interval `[a, b]` (seed).
- Barycentric interpolation on the points of both kinds, with the closed-form weights.
- Construction of a series from a function (a closure) on `[a, b]`: with a fixed length, and adaptive
  (double the size until the tail of the coefficients is small; the chopping rule is C8 below).
- Derivative, indefinite integral and definite integral of a series.
- Sum of two series and the product of two series (truncated to the output length).
- Real roots of a series on its interval by the eigenvalues of the colleague matrix, with an eigenvalue
  solver for upper Hessenberg matrices in this crate.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope (2026-11-30):

1. Minimax approximation by the Remez algorithm was later, not in 0.1; it is now in `src/remez.rs` (`docs/expansion/remez-minimax.md`). It needs a robust extremum search
   and an exchange step with its own fixtures; it does not fit a row of size m next to the other rows.
2. Roots use the colleague matrix, not recursive subdivision. The crate holds its own eigenvalue solver
   (Francis double-shift QR on an upper Hessenberg matrix, caller work space). The solver is a row of its
   own and the roots row depends on it. The degree limit is `MAX_ORDER = 256`.
3. The direct transforms keep their `O(n^2)` cosine sums and `MAX_LEN = 4097` limit.
   Four `_fast` transforms use an FFT, with `FAST_MAX_LEN = 2^24`. The caller supplies
   scratch from `fast_work_len`. They use radix two or Bluestein convolution. The `_u`
   forms of the second-kind direct transforms and series evaluation return standard
   deviations for independent input errors. Their values keep the same bits as the
   direct functions. `amplitude_phase` returns amplitude, phase, and their uncertainties.
   Rust and Go have these forms. See `docs/fast-transforms.md` for measured crossover
   lengths and round-trip error growth through `2^20`.
4. The adaptive rule is a simple rule of this crate (C8). It is not the rule of the chebfun paper on
   chopping (that paper was not read).
5. There is no series type: a series is a coefficient slice of the caller, and an interval is the small
   copy type `Interval<T>`. Points are in rising order (from -1 to 1).

Later, not in 0.1: piecewise
series (splitting at singularities, as chebfun does); recursive subdivision for roots of very high degree;
the series of a quotient or of a composition; Chebyshev series in two dimensions; complex coefficients;
Chebyshev polynomials of the third and fourth kind; the Python package (its own repository), calculator
pages, other languages, the platform matrix (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the routines need (`abs`, `copysign`, `min`, `max`, `sqrt`, `exp`, `sin`, `cos`, `acos`, conversions `from_f64`, `from_usize`, `to_f64`). All of them except `abs`, `copysign`, `min`, `max` go through `libm`. |
| C2 | No allocation. A routine that makes an array writes it into a slice of the caller. The length of the output slice is the size (`chebyshev_points_second(out)` writes `out.len()` points). A routine that needs scratch space takes `work: &mut [T]` with a stated minimum length (`from_fn`: `n`; `from_fn_adaptive`: the largest size; `roots`: `d^2 + 2 d`). |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `TooLarge { name, value, max }`, `LengthMismatch { name, expected, found }`, `SliceTooShort { name, needed, found }`, `EmptySlice { name }`, `NoConvergence { reason }`. Input rules, checked first, in argument order, before any work: an empty slice is `EmptySlice`; a slice longer than `MAX_LEN = 4097` is `TooLarge`; a NaN or infinite value in an input slice is `InvalidInput` with the name of the slice; a NaN or infinite scalar (`x`, `t`, `tol`) is `InvalidInput` with its name; an output slice whose length is set by the inputs and differs is `LengthMismatch` with the name of the output; a work slice that is too short is `SliceTooShort`; a value of the function of the caller that is not finite is `InvalidInput "f"`. Helpers: `crate::error::{check_finite, check_slice, check_values, check_len, check_min_len}`. |
| C4 | `Interval<T>`: `new(a, b)` (both finite, `a < b`, `b/2 - a/2 > 0` in the type; else `InvalidInput "a"` or `"b"`), `unit()`, `a()`, `b()`, `mid() = a/2 + b/2`, `half_width() = b/2 - a/2`, `from_unit(x) = mid + half x`, `to_unit(t) = (t - mid) / half`; both maps send the ends to the ends exactly. A series on `[a, b]` is `p(t) = sum_k c_k T_k(to_unit(t))`. A point outside the interval is accepted; it has no accuracy promise. |
| C5 | Points (seed): first kind `x_j = sin(pi (2j+1-n) / (2n))`, second kind `x_j = sin(pi (2j-m) / (2m))`, `m = n - 1`, rising order. The sine of the absolute numerator is computed and the sign set, so `x_j = -x_{n-1-j}` holds to the last bit; the second-kind ends are -1 and 1 exactly; the middle point of an odd `n` is 0 exactly. Measured: the largest error of the sine form in the generator is 0.81 eps; fixture factor `k = 4`. |
| C6 | Transforms (seed): the direct cosine sums of the spec `spec/transform.yaml` with the angle index reduced (`r = (j k) mod 2m`) and sequential summation; back by the Clenshaw sum at each point. Checks: values to coefficients `|y_k - c_k| <= k_vc eps vscale sqrt(n)`, coefficients to values `|y_j - v_j| <= k_cv eps csum sqrt(n)`; today `k_vc = k_cv = k_f = 16` (every measured error of the straight float method is below 1 unit). |
| C7 | Evaluation. Clenshaw (seed): `b_k = c_k + 2 x b_{k+1} - b_{k+2}`, `p = c_0 + x b_1 - b_2`; check `|y - o| <= k eps (csum + dterm)`, `k = 128` (f64) and `256` (f32) (largest straight-float errors 27.3 and 44.6 units). Barycentric (row): the second barycentric formula with the closed-form weights (second kind `(-1)^j`, halved at the ends; first kind `(-1)^j sin(pi (2j+1) / (2n))`); a point equal to a node gives the value exactly; check `|y - o| <= k eps lam`, `lam` the Lebesgue function times `max |f_j|`, `k = 32`. |
| C8 | Adaptive construction (row). Sizes `n = 17, 33, 65, ...` up to the largest size `<= min(coeffs.len(), MAX_LEN)`; `coeffs.len() >= 33` (two sizes). At each size: sample `f` at the second-kind points of the interval into `work`, transform into `coeffs[..n]`, `vscale = max |sample|`, threshold `th = vscale max(tol, 8 sqrt(n) eps)`. The size is resolved when every `|c_k|` with `k >= n / 2` is at most `th`. The rule stops at the first size that is resolved and whose previous size was resolved too (this second size defeats aliasing: a polynomial of degree up to `2 (n-1)` cannot pass both). The length is `L = 1 +` the largest `k` with `|c_k| > th` (`L = 1` when no coefficient is above `th`); `coeffs[L..]` is set to 0 and `L` returned. `tol` must be finite with `0 < tol < 1`. No stop: `NoConvergence` (the coefficients of the largest size stay in `coeffs`). The fixtures give `n_final` and a range `[L_lo, L_hi]` from the exact coefficients (`> 4 th` and `> th / 4`); a case with a size within a factor 4 of `th` is not in the file. |
| C9 | Calculus (row): derivative `d_{k-1} = d_{k+1} + 2 k c_k`, `d_0` halved, divided by `half` (output length `N`, last entry 0); integral `C_k = (c_{k-1} - c_{k+1}) / (2k)` (`k = 1`: `(2 c_0 - c_2) / 2`), `C_0` so that `F(a) = 0`, times `half` (output length `N + 1`); definite `half sum_{k even} 2 c_k / (1 - k^2)`. Checks `|y - o| <= k unit`, `k = 16`. |
| C10 | Algebra (row): `series_add` (output length `max`), `series_multiply` (`T_i T_j = (T_{i+j} + T_{abs(i-j)}) / 2`, the first `out.len()` coefficients of the exact product). `k = 16`. |
| C11 | Eigenvalues (row): Francis double-shift QR with deflation on a real upper Hessenberg matrix, `n <= MAX_ORDER = 256`, at most `30 n` iterations (`NoConvergence`), output sorted by real part, then imaginary part. Check per eigenvalue `|y - lambda| <= k eps |H|_F cond`, `k = max(16 n, 8 x` the error of `numpy.linalg.eigvals` in the type`)`. |
| C12 | Roots (row): the trim rule `d = max k with |c_k| > eps max |c|`; `d = 0` gives no root (the zero series is `InvalidInput "coeffs"`); `d = 1` the closed form; else the colleague matrix (upper Hessenberg form of `spec/roots.yaml`) and C11; real roots are eigenvalues with `|im| <= 8 sqrt(eps)` and real part in `[-1 - tau, 1 + tau]`, clamped and mapped to the interval, rising order. Check: the count exactly, `|y - r| <= k unit`, `unit = eps (half (sum|c| / |p'(x)| + 1) + |mid| + half)`, `k` per set at least 64 (today 64 for every set: the largest measured error of the colleague matrix with LAPACK in the type is 11.6 units). No promise for double roots. |
| C13 | One public module per routine group (`points`, `clenshaw`, `transform` in the seed; `barycentric`, `construct`, `adaptive`, `calculus`, `algebra`, `eigen`, `roots` for the rows), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). Only the seed routines are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

Hard cases in the fixtures: lengths 1 and 2 (degree 0 and 1); a function that is exactly a polynomial
(`const3`, `line`, `poly5`: the adaptive rule must stop at the sizes 17 and 33 with the exact length); a pole
just off the interval (`nearpole = 1 / (1.0625 - t)`, slow geometric decay, final size 513 in f64); `runge`
(final size 1025 in f64); `abs` (algebraic decay: `NoConvergence` within 129); an interval far from 0
(`[1000, 1001]`: the map loses digits, the `dterm` and `dscale` units hold this); close roots (`2^-10` apart),
a root outside the interval, a complex pair, a nearly unbalanced colleague matrix (`T_20`). f32 rules: the
f32 files round each input to f32 and compute the oracle at the rounded input; every tolerance unit uses
`eps = 2^-23`; the adaptive floor `8 sqrt(n) eps` is large in f32 (about `5.5e-6` at `n = 33`), so the f32
adaptive file uses `tol = 2^-19` and `2^-10`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
routines are set from the condition of the problem and from a straight float implementation in the generator,
not from the code of the row; `tests/replay_guard.rs` proves for every planned helper that a plain reference
form passes and a broken form fails. If a row cannot meet a tolerance with a correct method, the author
stops, does not change the fixture, and writes in the commit message: the routine, the fixture rows (set,
function, interval, `n`, index), the largest measured error in units of the fixture bound, and the method
used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `points`, `clenshaw`, `transform`, oracle, fixtures, stubs, specs, gate | - |
| BARYCENTRIC-INTERPOLATION | `barycentric`: 4 routines | - |
| FIXED-LENGTH-CONSTRUCTION-FROM-A-CLOSURE | `construct`: `from_fn` | - |
| ADAPTIVE-CONSTRUCTION-WITH-CHOPPING-RULE | `adaptive`: `from_fn_adaptive` | - |
| DERIVATIVE-AND-INTEGRALS-OF-A-SERIES | `calculus`: 3 routines | - |
| SUM-AND-PRODUCT-OF-SERIES | `algebra`: 2 routines | - |
| HESSENBERG-QR-EIGENVALUES | `eigen`: `hessenberg_eigenvalues` | - |
| COLLEAGUE-MATRIX-ROOTS | `roots`: `roots` | eigenvalue row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 21 routines in f64 and f32, callbacks, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI and a host callback, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes package, f64 and f32 routines, errors, fixture replay, thread checks, checked example, docs/python.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed (it is not installed on the build box). `cargo test --no-default-features` runs the no_std mode
  on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The tolerances of the planned routines are met today only by the reference forms of
  `tests/replay_guard.rs` (and, for eigenvalues and roots, by the oracle values themselves); no crate code
  exists for them yet.
- Route X: there is no independent Chebyshev package on the generator machine other than numpy (chebfun
  and chebpy are not installed). numpy.polynomial.chebyshev and numpy.linalg are a coarse float64 check
  only, and a second calculation (route S) in mpmath or sympy is the independent route.
