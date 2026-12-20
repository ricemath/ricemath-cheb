# Release notes

## Unreleased

Changes after the last release. These tools are in this repository. No package registry holds them.

- C library in `capi/`: a static and a shared library with the header `capi/include/ricemath_cheb.h`. Every routine works in `f64` and `f32`. Build it from a checkout; see [docs/c-api.md](docs/c-api.md).
- Go package in `go/`. `go get` does not work yet. Build it from a checkout; see [docs/go.md](docs/go.md).
- Perl, MATLAB and Octave, and Excel wrappers. Build them from a checkout; see [docs/perl.md](docs/perl.md), [docs/matlab.md](docs/matlab.md) and [docs/excel-xll.md](docs/excel-xll.md).
- Plain-language pages for every function in [docs/pages/functions.md](docs/pages/functions.md).

## Python: `pyrmathcheb` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust: `ricemath-cheb` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript and TypeScript: `@ricemath/cheb` 0.1.1 (2026-12-12)

- First release on npm.
- A WebAssembly module with a JavaScript wrapper. Every routine of the Rust crate is available.
- The results have the same bits as the Rust build.

## Python: `pyrmathcheb` 0.1.1 (2026-12-11)

- First release on PyPI.
- A Python package that calls the C library through `ctypes`.
- A checked example and notes in [docs/python.md](docs/python.md).

## Rust: `ricemath-cheb` 0.1.1 (2026-12-08)

- A new README for users, with install steps and an example.
- The package on crates.io has the same routines as 0.1.0.

## Rust: `ricemath-cheb` 0.1.0 (2026-12-07)

First release on crates.io.

- Shared types: `Float` (for `f32` and `f64`), `Error`, `Interval`, `MAX_LEN` and `MAX_ORDER`.
- Points: `chebyshev_points_first`, `chebyshev_points_second`.
- Transforms: `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`.
- Series evaluation with the Clenshaw method: `eval_series`, `eval_series_on`.
- Barycentric interpolation: `barycentric_weights_second`, `barycentric_weights_first`, `barycentric_eval`, `barycentric_eval_first`.
- Series from a function: `from_fn`, `from_fn_adaptive`.
- Calculus: `derivative`, `integral`, `definite_integral`.
- Algebra: `series_add`, `series_multiply`.
- Eigenvalues and roots: `hessenberg_eigenvalues`, `roots`.
- All 21 routines are in their modules and at the crate root.
- The crate supports `no_std`, does not allocate memory and uses `libm` for transcendental math.
