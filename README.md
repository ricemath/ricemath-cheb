# ricemath-cheb

This crate calculates with Chebyshev series and Chebyshev interpolation in Rust. It is for engineers and
scientists who approximate a smooth function on an interval. It gives Chebyshev points, coefficients from
function values, Clenshaw evaluation, barycentric interpolation, adaptive approximation, derivatives,
integrals, series sum and product, and real roots. The roots come from the colleague matrix (Good 1961).

- `no_std` (turn off the default `std` feature).
- No allocation.
- No `unsafe` code.
- Every function takes `f32` or `f64`.
- The same bits on every platform: all transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-cheb
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cheb = "0.1"
```

For `no_std`, use `ricemath-cheb = { version = "0.1", default-features = false }`.
The library name is `ricemath_cheb`.

## Example

Approximate a function, evaluate it and integrate it:

```rust
use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
// Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
let iv = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 33];
let mut work = [0.0_f64; 33];
let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
let series = coeffs.get(..len).ok_or("length")?;
let y = eval_series_on(iv, series, 1.5)?; // 2.25
let area = definite_integral(iv, series)?; // 8/3
assert!((y - 2.25).abs() < 1e-12);
assert!((area - 8.0 / 3.0).abs() < 1e-12);
```

## What you can calculate

- [Chebyshev points of the first and second kind](docs/guide/chebyshev-points.md)
- [Chebyshev coefficients from function values, and back](docs/guide/chebyshev-coefficients-from-values.md)
- [Evaluate a Chebyshev series (Clenshaw)](docs/guide/evaluate-chebyshev-series-clenshaw.md)
- [Interpolate values at Chebyshev points (barycentric)](docs/guide/barycentric-interpolation.md)
- [Approximate a function to a tolerance](docs/guide/approximate-function-adaptive.md)
- [Derivative and integral of a series](docs/guide/derivative-and-integral-of-series.md)
- [Add and multiply series](docs/guide/add-and-multiply-series.md)
- [Find real roots of a series](docs/guide/real-roots-of-series.md)

## Function index

A series is a slice of Chebyshev coefficients `c_0..c_{N-1}`. On `[a, b]` it is
`p(t) = sum_k c_k T_k(x)`, `x = (t - mid) / half`. Every function is generic over `f32` and `f64`.
`n` and `N` are slice lengths. "Unit" means the interval `[-1, 1]`. Limits: `MAX_LEN = 4097`, `MAX_ORDER = 256`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `chebyshev_points_first` | writes n points x_j in [-1, 1] (unit coordinate) | `out` slice, length n | Points of the first kind (Chebyshev-Gauss). |
| `chebyshev_points_second` | writes n points x_j in [-1, 1] (unit coordinate) | `out` slice, length n | Points of the second kind (Chebyshev-Lobatto, extrema). |
| `values_to_coeffs` | writes n coefficients (same unit as the values) | `values` at second-kind points, `coeffs` | Direct O(n^2) transform. |
| `coeffs_to_values` | writes n values (same unit as the coefficients) | `coeffs`, `values` | Values at second-kind points. |
| `values_first_to_coeffs` | writes n coefficients (unit of the values) | `values` at first-kind points, `coeffs` | First-kind version of `values_to_coeffs`. |
| `coeffs_to_values_first` | writes n values (unit of the coefficients) | `coeffs`, `values` | Values at first-kind points. |
| `eval_series` | value p(x) (unit of the coefficients) | `coeffs`, `x` (unit coordinate) | Clenshaw evaluation on [-1, 1]. |
| `eval_series_on` | value p(t) (unit of the coefficients) | `interval`, `coeffs`, `t` (interval coordinate) | Clenshaw evaluation on `[a, b]`. |
| `barycentric_weights_second` | writes n weights (no unit) | `out`, length n | Weights for second-kind points. |
| `barycentric_weights_first` | writes n weights (no unit) | `out`, length n | Weights for first-kind points. |
| `barycentric_eval` | interpolated value (unit of the values) | `values` at second-kind points, `x` (unit coordinate) | Barycentric Lagrange interpolation (Berrut and Trefethen 2004). |
| `barycentric_eval_first` | interpolated value (unit of the values) | `values` at first-kind points, `x` (unit coordinate) | First-kind version of `barycentric_eval`. |
| `from_fn` | writes n coefficients (unit of f) | `f` (value), `interval` (coordinate unit), `coeffs`, `work` (length >= n) | Fixed-length construction from a function. |
| `from_fn_adaptive` | length L of the series (count) and coefficients (unit of f) | `f` (value), `interval` (coordinate unit), `tol` (0 < tol < 1), `coeffs` (>= 33), `work` | Sizes 17, 33, 65, ... until two sizes in a row are resolved to `tol`. May return `NoConvergence`. |
| `derivative` | writes N coefficients (unit of p per unit of t) | `interval`, `coeffs`, `out` (length N) | Derivative series on `[a, b]`. |
| `integral` | writes N + 1 coefficients (unit of p times unit of t) | `interval`, `coeffs`, `out` (length N + 1) | Antiderivative series, zero at the left end. |
| `definite_integral` | one value (unit of p times unit of t) | `interval`, `coeffs` | Integral of p over `[a, b]`. |
| `series_add` | writes max(len a, len b) coefficients (unit of a and b) | `a`, `b` (same unit), `out` | Sum of two series. |
| `series_multiply` | writes product coefficients (unit of a times unit of b) | `a`, `b` (coefficient units), `out` | Product of two series, cut at the length of `out`. |
| `hessenberg_eigenvalues` | writes n real and n imaginary parts (unit of h) | `h` (n*n entries, matrix unit, destroyed), `n`, `re`, `im` | Eigenvalues of an upper Hessenberg matrix (Francis QR). |
| `roots` | count of real roots found; roots in interval coordinates | `interval`, `coeffs`, `out` (>= degree), `work` (>= d*d + 2*d) | Real roots in the interval by the colleague matrix. No promise for a double root. |

## Errors and number types

Every function returns `Result<_, Error>`. The `Error` enum is `#[non_exhaustive]`:

- `InvalidInput { name, reason }`: an input is NaN, infinite or out of domain (for example `tol` not in (0, 1)), or `f` returned a value that is not finite.
- `TooLarge { name, value, max }`: a length is above `MAX_LEN` (4097), or an order is above `MAX_ORDER` (256).
- `LengthMismatch { name, expected, found }`: a slice length does not match the other lengths.
- `SliceTooShort { name, needed, found }`: an output or work slice is too short.
- `EmptySlice { name }`: a slice has length 0.
- `NoConvergence { reason }`: an iteration did not stop within its limit.

Use `f32` or `f64` for every function. The type comes from the arguments.
The crate allocates nothing, with or without the `std` feature.

## Accuracy and validation

`docs/validation-report.json` holds 42 entries (21 routines, each in `f64` and `f32`) and 3047 fixture rows.
Each row compares the result with an mpmath value at 60 digits (route O).
The report gives the largest error divided by its fixture bound. A value of at most 1 passes.
The largest value is 0.6723. Other routes are a second exact calculation (sympy) and numpy in `float64`.
These are measured fixture results. They are not error guarantees for all inputs.
The ranges for each routine are in `spec/*.yaml`.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. The package `pyrmathcheb` calls the C library with ctypes, and its platform wheels hold that library. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust crate, with every routine in `f64` and `f32`. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper. Each result has the bits of the Rust result, and callbacks are plain JavaScript functions. Status: complete, not yet published. Install the JavaScript package from npm with `npm install @ricemath/cheb`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `cheb`, standard library only, `float32` and `float64`). Status: complete, not yet published. Install it with `go get ricemath.com/cheb@latest`. Package page: https://pkg.go.dev/ricemath.com/cheb. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Cheb`, with FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in for Excel. Status: complete, not yet published. See the folder [excel/][excel-folder].

[excel-folder]: excel/

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in (64-bit Excel for Windows only). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.cheb`, one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs in `spec/` cite these sources. The read state is as the specs record it. `none` means that the authors did not read the source.

- Clenshaw 1955, A note on the summation of Chebyshev series (read: none).
- Good 1961, The colleague matrix (read: none).
- Francis 1961, 1962, The QR transformation (read: none).
- Berrut and Trefethen 2004, Barycentric Lagrange interpolation, SIAM Review (read: none).
- Higham 2004, The numerical stability of barycentric Lagrange interpolation (read: none).
- Aurentz and Trefethen 2017, Chopping a Chebyshev series (read: none).
- Trefethen, Approximation Theory and Approximation Practice (read: none).
- Mason and Handscomb 2003, Chebyshev Polynomials (read: none).
- Golub and Van Loan, Matrix Computations, 4th ed. (read: none).
- numpy 2.3.5 `numpy.polynomial.chebyshev` and `numpy.linalg.eigvals`, chebfun and chebpy: reference values or behaviour only; source not read.

## JavaScript and WebAssembly

The WebAssembly module gives every routine to JavaScript with the bits of the Rust result.
Callbacks are plain JavaScript functions. Install it with `npm install @ricemath/cheb`; see [docs/wasm.md](docs/wasm.md).

## Python

The PyPI package `pyrmathcheb` uses ctypes to call the C library, which its platform wheels hold.
See [docs/python.md](docs/python.md) for setup, the API, threads, and a checked example.

## Licence

The licence is MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check the crate.
