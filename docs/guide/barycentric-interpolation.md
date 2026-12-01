# Interpolate values at Chebyshev points with the barycentric formula

Compute barycentric Lagrange interpolation at Chebyshev points with the second
barycentric formula (Berrut and Trefethen 2004). The result has the sample unit;
the evaluation coordinate on `[-1, 1]` is dimensionless.

## Interpolate samples of both point kinds

The example prints the interpolation of dimensionless `f(x) = x` between nodes.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{barycentric_eval, barycentric_eval_first, chebyshev_points_first};
use std::io::Write;
// Dimensionless linear function f(x) = x on [-1, 1].
let values = [-1.0_f64, 0.0, 1.0];
let x = 0.5;
let y = barycentric_eval(&values, x)?;
let mut first = [0.0_f64; 3];
chebyshev_points_first(&mut first)?;
let y_first = barycentric_eval_first(&first, x)?;
assert!((y - x).abs() <= f64::EPSILON);
assert!((y_first - x).abs() <= f64::EPSILON);
assert_eq!(barycentric_eval(&values, -1.0)?, -1.0);
writeln!(
    std::io::stdout(),
    "second-kind p({x}) = {y}; first-kind p({x}) = {y_first}"
)?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `values` | Sample unit | Finite, length `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `x` | Dimensionless | Finite; accuracy on `[-1, 1]` | Nonfinite: `InvalidInput`; extrapolation accepted |
| `out` for weight routines | Dimensionless weights | Length `1..=4097` | `EmptySlice` or `TooLarge` |

## Handle errors and keep the sample order

Correct nonfinite inputs and resize slices for length errors. Propagate errors with `?`.
Use `barycentric_eval` for second-kind points and `barycentric_eval_first` for first-kind points.
Both require samples in rising point order. They compute weights internally.
Use `barycentric_weights_second` or `barycentric_weights_first` only if you need the weights themselves.
Map a physical coordinate with `Interval::to_unit` before evaluation.
At an exact point the result is the stored sample exactly, including the single-point case.
The routines do not detect the wrong point kind or sample order.
Extrapolation has no accuracy promise and can give nonfinite results without an error.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes). Zero means zero measured fixture error.

| Routine | f64 | f32 |
|---|---|---|
| `barycentric_eval` | 0.05843 | 0.02496 |
| `barycentric_eval_first` | 0.02814 | 0.03285 |
| `barycentric_weights_second` | 0 | 0 |
| `barycentric_weights_first` | 0.6094 | 0.6723 |

These are measured fixture results, not guarantees for all inputs.
The [spec](../../spec/barycentric.yaml) scales interpolation bounds with machine
epsilon and a weighted sample scale. `f32` has less precision than `f64`.
A coordinate rounded to a node returns that node's sample; retain enough coordinate precision.

## Related

[Generate Chebyshev points](chebyshev-points.md), or [transform values to coefficients](chebyshev-coefficients-from-values.md)
and [evaluate with Clenshaw](evaluate-chebyshev-series-clenshaw.md).
