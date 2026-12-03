# Changelog

## Unreleased

- Python package `python/ricemath_cheb/` uses ctypes, with fixture replay, thread checks, and a checked example in [docs/python.md](docs/python.md); not published.

- C library `capi/` (static and shared library, header `capi/include/ricemath_cheb.h`, every routine in f64 and f32, callbacks for the construction routines, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/cheb`, private, not published); every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not yet published)

- Shared API: sealed `Float` for f32 and f64, `Error`, `Interval`, `MAX_LEN` and `MAX_ORDER`.
- Points: `chebyshev_points_first`, `chebyshev_points_second`.
- Transforms: `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`,
  `coeffs_to_values_first`.
- Clenshaw evaluation: `eval_series`, `eval_series_on`.
- Barycentric interpolation: `barycentric_weights_second`, `barycentric_weights_first`,
  `barycentric_eval`, `barycentric_eval_first`.
- Construction from a function: `from_fn`, `from_fn_adaptive`.
- Calculus: `derivative`, `integral`, `definite_integral`.
- Algebra: `series_add`, `series_multiply`.
- Eigenvalues and roots: `hessenberg_eigenvalues`, `roots`.
- All 21 routines are available in their modules and at the crate root.
- The [validation report](docs/validation-report.json) records the largest route O error for each
  routine in f64 and f32. The gate checks the report against a new run of the validation example.
- The crate supports `no_std`, has no allocation and uses `libm` for transcendental math.
- Publishing stays disabled. The owner follows the [release checklist](docs/release-checklist-0.1.md).
