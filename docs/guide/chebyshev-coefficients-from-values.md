# Compute Chebyshev coefficients from function values and back

Compute Chebyshev coefficients from samples at Chebyshev points with direct cosine sums.
Coefficients and reconstructed values have the same unit as the samples.
The transform works with first-kind or second-kind points in rising order.

## Transform samples and recover values

The example prints the coefficients of dimensionless `x^2` and the recovered samples.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{coeffs_to_values, values_to_coeffs};
use std::io::Write;
// Dimensionless x^2 at the second-kind points -1, 0, 1.
let values = [1.0_f32, 0.0, 1.0];
let mut coeffs = [0.0; 3];
let mut recovered = [0.0; 3];
values_to_coeffs(&values, &mut coeffs)?;
coeffs_to_values(&coeffs, &mut recovered)?;
assert_eq!(coeffs, [0.5, 0.0, 0.5]);
assert_eq!(recovered, values);
writeln!(
    std::io::stdout(),
    "coeffs = {coeffs:?}; values = {recovered:?}"
)?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `values` in a forward transform | Sample unit | Finite, length `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `coeffs` in an inverse transform | Sample unit | Finite, length `1..=4097` | Same errors |
| Output slice | Sample unit | Length equal to input length | `LengthMismatch` |

## Handle errors and choose the point kind

Correct nonfinite inputs and resize slices for length errors. Propagate errors with `?`.
For second-kind points, use `values_to_coeffs` and `coeffs_to_values`.
For first-kind points, use `values_first_to_coeffs` and `coeffs_to_values_first`.
The routines do not detect samples in the wrong order or from the wrong point set.

Coefficients mean `sum c_k T_k(x)`, with no extra half factor on `c_0`.
A single sample gives a constant series. The sums are direct, not FFT transforms.
The coefficient length sets the interpolation degree; it does not set an error tolerance.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes). These are not relative errors.

| Routine | f64 | f32 |
|---|---|---|
| `values_to_coeffs` | 0.01516 | 0.01634 |
| `coeffs_to_values` | 0.05440 | 0.05635 |
| `values_first_to_coeffs` | 0.02946 | 0.07443 |
| `coeffs_to_values_first` | 0.03288 | 0.02981 |

These are measured fixture results, not guarantees for all inputs.
The [spec](../../spec/transform.yaml) scales bounds with machine epsilon,
the input scale, and the square root of the length. `f32` has less precision than `f64`.
A round trip can have rounding error; the exact equality above is specific to this example.

## Related

[Generate points](chebyshev-points.md), then [evaluate the series with Clenshaw](evaluate-chebyshev-series-clenshaw.md).
See [the function index](../../README.md#function-index) for `from_fn` to sample a closure directly.
