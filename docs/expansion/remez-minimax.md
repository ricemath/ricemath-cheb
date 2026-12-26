# Remez minimax approximation (Rust)

Module `src/remez.rs`, spec `spec/remez.yaml`. Source: the Wikipedia article "Remez algorithm", read on
2026-12-24 (`read: via` the task CHEB-REMEZ-MINIMAX-RS). The code is written from the equations of the task.

## Signatures

```rust
pub const MAX_DEGREE: usize = 50;
pub struct MinimaxOptions<T> { pub tol: T, pub max_iter: usize } // Default: tol 1e-3, max_iter 60
pub enum MinimaxStatus { Converged, RoundingLimit }
pub struct Minimax<T> { pub levelled_error: T, pub max_error: T, pub iterations: usize, pub status: MinimaxStatus }

pub fn minimax_work_len(degree: usize) -> Result<usize, Error>; // 7 (degree + 2) + 2
pub fn minimax<T: Float, F: FnMut(T) -> T>(
    f: F, a: T, b: T, degree: usize, options: MinimaxOptions<T>,
    coeffs: &mut [T], work: &mut [T]) -> Result<Minimax<T>, Error>;
pub fn minimax_weighted<T: Float, F: FnMut(T) -> T, W: FnMut(T) -> T>(
    f: F, w: W, interval: Interval<T>, degree: usize, options: MinimaxOptions<T>,
    coeffs: &mut [T], work: &mut [T]) -> Result<Minimax<T>, Error>;
```

`coeffs.len() == degree + 1`. The coefficients are in the convention of the crate: `p(t) = sum c_k T_k(x)`,
`x = (t - mid) / half`. `levelled_error` is `|E|` (a lower bound of the best error, in the units of `w f`);
`max_error` is the largest measured `|w (p - f)|` (an upper bound).

## Measured accuracy

`tests/remez.rs` against `tests/data/remez.tsv` (mpmath, 45 digits; `tools/oracle/gen_remez.py`), f64, `tol = 1e-8`:
exp on `[-1, 1]` with degrees 1 to 12, relative exp on `[0, 1]`, sin on `[0, pi/2]`. The levelled error agrees
with the reference within `2e-8` of itself plus `5e-14`; the coefficients agree within `1e-7 E + 5e-14`.
`x^(n+1)` has `E = 2^-n` and the error curve `T_(n+1) / 2^n` (n = 0 to 8). `|x|` with degree 2 has `E = 1/8`.
Each fit has at least `n + 2` alternating extreme points, and the error is never larger than that of `from_fn`.
Exp needs 1 to 4 solves. Degree 50 stops at the rounding limit.

## Left out, with the reason

- `_u` and `_propagate` forms: the result is not a smooth function of the values of `f` (the reference points
  move with `f`), so a first-order rule has no use.
- `_f32` forms: the routines are generic, and `f32` works (tested at degree 4).
- Degree above 50: the task limit. The work space grows with the degree.
- Functions with a jump, and symmetric cases where the start points give `E = 0` and the exchange finds fewer
  than `n + 2` extreme points: the call returns `NoConvergence`. A start from the extreme points of `T_(n+1)`
  handles `|x|`.
- The stop rule adds `16 eps max |w f|` to the tolerance, because the measured error cannot be better than that.
- Languages that have the functions now: C (`capi/`, `rm_cheb_minimax`, `rm_cheb_minimax_weighted`, `rm_cheb_minimax_work_len`, with `_f32` forms), Python (ctypes layer), R, Perl, Fortran, Java (tested), C# (written; the build was not run offline), Go (`go/remez.go`) Ada (`ada/src/ricemath_cheb-remez.ads`; its AUnit test was not run offline) and WebAssembly with JavaScript (`wasm/`, `minimax`, `minimaxWeighted`, `minimaxWorkLen`; a callback error is caught in JavaScript and thrown after the call).
- Not offered, with the reason on their pages: COBOL (cobol/) and Excel XLL (excel-xll/), because a COBOL program or a worksheet cannot pass a callback to the C call. Not done yet: pyo3 module of Python, and MATLAB and Octave (matlab/). The Excel add-in (excel/) cannot offer them: a worksheet cannot pass a callback.
- In C, `status` of the result is 0 for converged and 1 for the rounding limit; a callback must not unwind. The Python, R, Perl and Fortran layers catch a callback error (Fortran has none), return NaN to the C call and raise the error after it.
