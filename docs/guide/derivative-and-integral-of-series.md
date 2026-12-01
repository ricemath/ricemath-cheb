# Derivative and integral of a Chebyshev series

Differentiate a Chebyshev series, build its antiderivative (indefinite integral), or compute
its definite integral (quadrature of the series) on `[a, b]`. The derivative has the unit of
`p` per unit of `t`; an integral has the unit of `p` times the unit of `t`.

## Differentiate and integrate on an interval

The example uses the dimensionless `p(t) = t` on `[0, 4]`, with coefficients `[2, 2]`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{Interval, definite_integral, derivative, integral};
use std::io::Write;
// Dimensionless p(t) = t on [0, 4].
let interval = Interval::new(0.0_f64, 4.0)?;
let coeffs = [2.0, 2.0];
let mut slope = [0.0; 2];
let mut anti = [0.0; 3];
derivative(interval, &coeffs, &mut slope)?;
integral(interval, &coeffs, &mut anti)?;
let area = definite_integral(interval, &coeffs)?;
assert_eq!(slope, [1.0, 0.0]);
assert_eq!(anti, [3.0, 4.0, 1.0]);
assert_eq!(area, 8.0);
writeln!(
    std::io::stdout(),
    "derivative = {slope:?}; integral = {anti:?}; area = {area}"
)?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `coeffs` | Unit of `p` | Finite, length `N` in `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `interval` | Coordinate unit of `t` | Finite, `a < b`, positive half width in the type | `Interval::new` gives `InvalidInput` |
| `out` for `derivative` | Unit of `p` per unit of `t` | Length exactly `N` | `LengthMismatch` |
| `out` for `integral` | Unit of `p` times unit of `t` | Length exactly `N + 1` | `LengthMismatch` |

## Handle errors and use the correct interval

Pass the interval that you used to construct the series. The interval half width scales
the results. The last coefficient of the derivative is zero. The antiderivative from
`integral` is zero at the left end `a`. Use `definite_integral` for the integral over all
of `[a, b]`. For a part of the interval, evaluate the antiderivative at both limits and
subtract. An antiderivative of 4097 coefficients has 4098, which is above the length limit
of the other routines. Errors leave `out` unchanged. Propagate errors with `?`.
Finite inputs do not guarantee a finite result after overflow.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes). Zero means zero measured fixture error.

| Routine | f64 | f32 |
|---|---|---|
| `derivative` | 0 | 0.005388 |
| `integral` | 0.01563 | 0.009594 |
| `definite_integral` | 0.007576 | 0.02000 |

These are measured fixture results, not guarantees for all inputs. The report measures
the arithmetic on the given coefficients, not the error of your approximation.
The [spec](../../spec/calculus.yaml) states the recurrences and the ranges.

## Related

[Approximate a function](approximate-function-adaptive.md) to get coefficients, or
[evaluate a series](evaluate-chebyshev-series-clenshaw.md).
