# pyrmathcheb

`pyrmathcheb` calculates with Chebyshev series and Chebyshev interpolation in Python.
It is for engineers and scientists who approximate a smooth function on an interval.
It uses Clenshaw evaluation and barycentric interpolation (Berrut and Trefethen 2004).
It finds real roots with the colleague matrix (Good 1961).

## Install

```sh
pip install pyrmathcheb
```

The package needs Python 3.11 or later. A wheel has no runtime dependency and needs no compiler.
Each wheel holds a compiled module, a `ctypes` layer and the C library.

Read the [install guide](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-notes.md).

We build wheels for these platforms:

- Linux (manylinux_2_28): x86_64 and aarch64.
- macOS: x86_64 and arm64.
- Windows: AMD64.

For a build from source, read the
[install instructions](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md#install).

## Example

This example approximates `t * t` on `[0, 2]`. Then it evaluates and integrates the series.

```python
import pyrmathcheb as rc

interval = (0.0, 2.0)
coeffs = [0.0] * 33
work = [0.0] * 33
length = rc.from_fn_adaptive(lambda t: t * t, interval, 1e-12, coeffs, work)
series = coeffs[:length]
print(f"value at 1.5: {rc.eval_series_on(interval, series, 1.5):.6f}")
print(f"integral: {rc.definite_integral(interval, series):.6f}")
```

The example prints this output:

```text
value at 1.5: 2.250000
integral: 2.666667
```

## What you can calculate

Each function below uses `f64`. Each function also has an `f32` version with the suffix `_f32`.

| Group | Functions |
|---|---|
| Chebyshev points of the first and second kind | `chebyshev_points_first`, `chebyshev_points_second` |
| Coefficients from values, and back | `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first` |
| Approximation of a Python function | `from_fn`, `from_fn_adaptive` |
| Series evaluation | `eval_series`, `eval_series_on` |
| Barycentric interpolation | `barycentric_weights_first`, `barycentric_weights_second`, `barycentric_eval`, `barycentric_eval_first` |
| Derivatives | `derivative`, `derivative_at`, `derivative_n` |
| Integrals | `integral`, `definite_integral`, `integral_between` |
| Quadrature weights | `clenshaw_curtis_weights`, `fejer_weights` |
| Series sums and products | `series_add`, `series_multiply`, `series_multiply_x` |
| Conversion to and from powers of x | `series_from_monomial`, `series_to_monomial` |
| Real roots and eigenvalues | `roots`, `hessenberg_eigenvalues` |

The [API reference](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md#api)
gives the return type of each function.

## Errors and number types

An interval is a tuple `(a, b)` with finite ends and `a < b`.
Input arrays accept float sequences.
Output and work arrays must be mutable sequences, such as lists.
You supply the size of each output and work array.
An `_f32` function rounds its inputs to `f32`.
It returns Python floats that hold the `f32` values.
The largest array length is 4097. The largest order is 256.

`ChebError` is the base class of all numeric errors.

| Exception | Meaning | Also a subclass of |
|---|---|---|
| `InvalidInputError` | An input value is not valid. | `ValueError` |
| `TooLargeError` | A length or order exceeds a limit. | `ValueError` |
| `LengthMismatchError` | Lengths differ. | `ValueError` |
| `SliceTooShortError` | An array is too short. | `ValueError` |
| `EmptySliceError` | An array is empty. | `ValueError` |
| `NoConvergenceError` | A method did not converge. | `ArithmeticError` |
| `NullPointerError` | A null pointer has a positive length. | `ValueError` |
| `PanicError` | The C library caught a Rust panic. | |
| `UnknownError` | The error kind is unknown. | |

The import raises `LibraryNotFoundError`, a subclass of `OSError`, if the C library is missing.
If your Python function raises an exception, the package raises that exception again.

## Accuracy

The validation report has 42 entries (21 routines, each in `f64` and `f32`) and 3047 fixture rows.
Each row compares a result of the Rust core with an mpmath value at 60 digits.
The report gives the largest error divided by its fixture bound.
A value of at most 1 passes. The largest value is 0.6723.
Other checks use exact sympy calculations and numpy in `float64`.
These are measured fixture results. They are not error guarantees for all inputs.
Read the
[validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate [`ricemath-cheb`](https://crates.io/crates/ricemath-cheb).

## Licence

`MIT OR Apache-2.0`
