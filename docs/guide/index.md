# Chebyshev series and interpolation how-to guides

How to compute Chebyshev points, coefficients, interpolation, approximation, derivatives,
integrals and roots in Rust with `ricemath-cheb` (`f32`, `f64`), grouped as the [README](../../README.md).

## What you can compute

- [Chebyshev points of the first and second kind](chebyshev-points.md): get Chebyshev-Gauss and Chebyshev-Lobatto points.
- [Chebyshev coefficients from function values, and back](chebyshev-coefficients-from-values.md): transform samples to coefficients and coefficients to samples.
- [Evaluate a Chebyshev series (Clenshaw)](evaluate-chebyshev-series-clenshaw.md): get the value of a series at a point.
- [Interpolate values at Chebyshev points (barycentric)](barycentric-interpolation.md): get values between samples without coefficients.
- [Approximate a function to a tolerance](approximate-function-adaptive.md): build a series of adaptive or fixed length from a function.
- [Derivative and integral of a series](derivative-and-integral-of-series.md): differentiate, find the antiderivative and compute the definite integral.
- [Add and multiply series](add-and-multiply-series.md): get the sum and the product of two series.
- [Find real roots of a series](real-roots-of-series.md): solve `p(t) = 0` with the colleague matrix.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give each reading a standard deviation and get one for each result.

## Other languages

- [C library](../c-api.md): call the routines from C. Build it from the source with the steps on its page.
- [WebAssembly module](../wasm.md): call the routines from JavaScript. Install it with `npm install @ricemath/cheb`; the page also gives source build steps.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Chebyshev nodes, Chebyshev-Gauss or Chebyshev-Lobatto points | `chebyshev_points_first`, `chebyshev_points_second` | [Points](chebyshev-points.md) |
| Chebyshev transform and inverse, discrete cosine sums | `values_to_coeffs`, `values_first_to_coeffs`, `coeffs_to_values`, `coeffs_to_values_first` | [Coefficients](chebyshev-coefficients-from-values.md) |
| Evaluate a Chebyshev polynomial expansion, Clenshaw recurrence | `eval_series`, `eval_series_on` | [Clenshaw](evaluate-chebyshev-series-clenshaw.md) |
| Barycentric Lagrange interpolation, polynomial interpolation of samples | `barycentric_eval`, `barycentric_eval_first` | [Barycentric](barycentric-interpolation.md) |
| Barycentric weights | `barycentric_weights_second`, `barycentric_weights_first` | [Barycentric](barycentric-interpolation.md) |
| Chebyshev approximation of a function, chopping, tolerance | `from_fn_adaptive` | [Approximate](approximate-function-adaptive.md) |
| Interpolant of fixed degree from a function | `from_fn` | [Approximate](approximate-function-adaptive.md) |
| Differentiate, slope, rate of change | `derivative` | [Derivative and integral](derivative-and-integral-of-series.md) |
| Antiderivative, indefinite integral, cumulative integral | `integral` | [Derivative and integral](derivative-and-integral-of-series.md) |
| Definite integral, area under a curve, quadrature of a series | `definite_integral` | [Derivative and integral](derivative-and-integral-of-series.md) |
| Sum or product of two series | `series_add`, `series_multiply` | [Add and multiply](add-and-multiply-series.md) |
| Zeros, roots, solve `f(t) = 0`, colleague matrix | `roots` | [Roots](real-roots-of-series.md) |
| Eigenvalues of an upper Hessenberg matrix, Francis QR | `hessenberg_eigenvalues` | [Roots](real-roots-of-series.md) |
| Standard deviation of each input, error propagation, uncertain values | `values_to_coeffs_u` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
