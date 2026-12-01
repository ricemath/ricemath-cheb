# Evaluate a Chebyshev series with Clenshaw's recurrence

Evaluate a Chebyshev series with Clenshaw's backward recurrence (Clenshaw 1955).
The result has the unit of the coefficients. Use `eval_series` for a dimensionless
coordinate on `[-1, 1]`, or `eval_series_on` for an interval coordinate.

## Evaluate on a physical interval

The example prints the value of `T_1` mapped to `[0, 4]` at `t = 3`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{Interval, eval_series, eval_series_on};
use std::io::Write;
// Dimensionless T_1 on [0, 4]; t uses the interval's coordinate unit.
let interval = Interval::new(0.0_f64, 4.0)?;
let coeffs = [0.0, 1.0];
let t = 3.0;
let y = eval_series_on(interval, &coeffs, t)?;
assert_eq!(y, 0.5);
assert_eq!(eval_series(&coeffs, interval.to_unit(t))?, y);
writeln!(std::io::stdout(), "p({t}) = {y}")?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `coeffs` | Output quantity unit | Finite, length `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `x` for `eval_series` | Dimensionless | Any finite value; accuracy on `[-1, 1]` | Nonfinite: `InvalidInput`; extrapolation accepted |
| `t` for `eval_series_on` | Interval coordinate unit | Any finite value; accuracy on `[a, b]` | Nonfinite: `InvalidInput`; extrapolation accepted |
| `a`, `b` for `Interval::new` | Same coordinate unit as `t` | Finite, `a < b`, positive half width in the type | `InvalidInput` |

## Handle errors and avoid coordinate mix-ups

Correct nonfinite data for `InvalidInput`. Resize coefficients for length errors.
Propagate errors with `?`. If you match `Error`, include a fallback arm.
Coefficients are in the Chebyshev basis, not the monomial basis; do not halve `c_0`.
Use the same interval that you used to construct the coefficients.
Outside the interval, the polynomial can grow rapidly and has no accuracy promise.
Finite inputs do not guarantee a finite result after overflow.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes), not a relative error or a digit count.

| Routine | f64 | f32 |
|---|---|---|
| `eval_series` | 0.2129 | 0.1740 |
| `eval_series_on` | 0.2129 | 0.1740 |

These are measured fixture results, not guarantees for all inputs.
The [spec](../../spec/eval_series.yaml) includes coefficient scale and coordinate
mapping error in its bounds. `f32` has less precision than `f64`.
Narrow intervals far from zero can lose coordinate digits, as [PLAN C7](../../PLAN.md#design-points) describes.

## Related

[Transform samples to coefficients](chebyshev-coefficients-from-values.md), or
[interpolate samples directly](barycentric-interpolation.md).
See [the function index](../../README.md#function-index) for `from_fn` and `from_fn_adaptive`.
