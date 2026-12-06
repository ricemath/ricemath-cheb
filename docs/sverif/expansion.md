# Cheb expansion plan after release 0.1 (row CHEB-SVERIF-3-EXPAND)

Scope: package `ricemath-cheb`, catalog shelf row NUM-6. This is a plan. It writes no code.
Sources read: AGENTS.md, PLAN.md, PROVENANCE.md, spec/ and the `pub use` lines of src/lib.rs.
chebfun and chebpy (BSD-3-Clause) are not installed and were not read.
`SKIPPED: download of upstream sources (AGENTS.md section 1 forbids a download by a row; names come from PLAN.md and the catalog row only)`.
Routes: O = mpmath 60 digits, X = numpy float64, P = property check. Sizes count rows of size m for the Rust
function with spec, oracle and fixtures; each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work (+5).
Some helpers already exist in src/ (`derivative_at`, `series_extrema`, `series_quotient`, `series_compose`,
`series_to_monomial`); they are not listed again.

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `chebyshev_points_on<T>(iv: Interval<T>, out: &mut [T])` | Sample points on `[a, b]` without a manual map (frequent use) | textbook definition; none | O | 1 row; +5 | none |
| 2 | Convenience | `series_trim<T>(coeffs: &[T], tol: T) -> Result<usize, Error>` | Drop tail terms below a tolerance, as `from_fn_adaptive` does inside (chebfun `simplify`, name only) | chebfun BSD-3 (idea, not read) | O | 1 row; +5 | none |
| 3 | Convenience | `series_subtract<T>(a, b, out)` and `series_scale<T>(c, s, out)` | Difference and scaling now need a manual negate (frequent use) | textbook; none | O | 1 row; +5 | none |
| 4 | Convenience | `eval_series_many<T>(iv, coeffs, ts: &[T], out)` | Batch form of `eval_series_on` (batch forms) | textbook; none | O | 1 row; +5 | none |
| 5 | Convenience | `roots_complex<T>(iv, coeffs, out_re, out_im, work) -> Result<usize, Error>` | All roots, not only real ones in `[a, b]`; `roots` already computes them (numpy `chebroots`) | numpy BSD-3 (route X only) | O | 1 row; +5 | none |
| 6 | Convenience | `series_l2_norm<T>(iv, coeffs) -> Result<T, Error>` | Norm of a series from the square and `definite_integral` (ATAP topic) | Trefethen ATAP (book; locator must be read) | O | 1 row; +5 | owner check of method |
| 7 | Convenience | `series_power<T>(a, k: u32, out)` | Powers by repeated `series_multiply` with exact length (frequent use) | textbook; none | O | 1 row; +5 | none |
| 8 | Sibling | `remez_minimax(iv, f, degree, coeffs, work)` | PLAN.md item 1 (minimax). Reason then: needs a robust extremum search and an exchange step. Holds in part: `series_extrema` now exists; the exchange step and its fixtures remain | chebfun `remez` BSD-3 (not read); Trefethen ATAP | O | 3 to 4 rows; +5 | extremum search review; new generator |
| 9 | Sibling | FFT transforms and sizes above 4097 | PLAN.md item 3 (direct O(n^2) sums, `MAX_LEN = 4097`). Still holds: `libm` is the only dependency and no FFT exists | textbook FFT; none | O | 2 rows; +5 | owner decision on `MAX_LEN` |
| 10 | Sibling | Piecewise series (split at singularities) | PLAN.md "later" list. Still holds: a series is a slice, no type exists | chebfun BSD-3 (name only) | O | 4+ rows; +5 | type design without allocation; owner decision |
| 11 | Sibling | Third and fourth kind: points, evaluation | PLAN.md "later" list. Still holds, low demand | Mason and Handscomb (book, unread) | O | 2 rows; +5 | research; book check |
| 12 | Sibling | Complex coefficients: evaluation and roots | PLAN.md "later" list. Still holds: `Float` has no complex type | textbook; none | O | 3 rows; +5 | `Float` change (owner); new fixtures |
| 13 | Sibling | Two dimensions: tensor series, `from_fn_2d`, `eval_series_2d` | PLAN.md "later" list. Still holds; needs a size rule | chebfun2 BSD-3 (unread) | O | 4 rows; +5 | owner decision |
| 14 | Adjacent | `series_economize(coeffs, tol, out)`: degree reduction | Lower degree with a bounded error (ATAP topic) | Trefethen ATAP | O | 1 to 2 rows; +5 | none |
| 15 | Adjacent | `least_squares_fit(xs, ys, deg, coeffs, work)` | Fit data, not a function (frequent use). Owner: the statistics or linear algebra crate, not NUM-6 | textbook | O | 2 rows; +5 | other crate decision |
| 16 | Adjacent | Spectral ODE and linear solve (differentiation matrix) | chebfun `chebop` topic. Owner: the ODE crate of the catalog, not NUM-6 | chebfun BSD-3 (name only); ATAP | O | 4+ rows | another crate; dense solver |

No candidate uses data with its own source terms.

## Ranked list (best use per size first)

1. `chebyshev_points_on` (proposed/chebyshev_points_on.yaml): decide the name and the `out` length rule.
2. `series_subtract` (proposed/series_subtract.yaml): decide whether `series_scale` goes in the same row.
3. `eval_series_many` (proposed/eval_series_many.yaml): decide the length rule of `out` against `ts`.
4. `roots_complex` (proposed/roots_complex.yaml): decide the order of complex roots and the work size.
5. `series_trim` (proposed/series_trim.yaml): decide relative or absolute `tol` and the match with C8.
6. `series_l2_norm` (proposed/series_l2_norm.yaml): decide the method and cite a book page that is read.
7. `series_power`: decide the output length rule.
8. `series_economize`: decide the error bound it promises.
9. `remez_minimax`: decide the extremum search and the exchange fixtures.
10. FFT transforms: decide the new `MAX_LEN`.
11. Complex series (12), tensor series (13), piecewise (10), third and fourth kind (11): owner scope decisions.
12. `least_squares_fit` (15) and spectral ODE (16): decide the owning crate first.
