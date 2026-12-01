# Add and multiply Chebyshev series

Compute the sum and the product of two Chebyshev series from their coefficients, with the
identity `T_i T_j = (T_{i+j} + T_{|i-j|}) / 2`. The sum has the unit of the inputs; the
product has the unit of `a` times the unit of `b`.

## Add and multiply two series

The example uses the dimensionless `a = 1 + x` and `b = x` on `[-1, 1]`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{series_add, series_multiply};
use std::io::Write;
// Dimensionless a = 1 + x and b = x.
let a = [1.0_f64, 1.0];
let b = [0.0, 1.0];
let mut sum = [0.0; 2];
let mut product = [0.0; 3];
series_add(&a, &b, &mut sum)?;
series_multiply(&a, &b, &mut product)?;
assert_eq!(sum, [1.0, 2.0]);
assert_eq!(product, [0.5, 1.0, 0.5]);
writeln!(std::io::stdout(), "sum = {sum:?}; product = {product:?}")?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `a`, `b` for `series_add` | Same unit | Finite, length `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `a`, `b` for `series_multiply` | Any units | Finite, length `1..=4097` | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| `out` for `series_add` | Unit of `a` and `b` | Length exactly the larger of the two lengths | `LengthMismatch` |
| `out` for `series_multiply` | Unit of `a` times unit of `b` | Length `1..=4097` | `EmptySlice` or `TooLarge` |

## Size the product and keep the same interval

Both series must be on the same interval. The routines take no interval and cannot detect
a difference. The full product has `a.len() + b.len() - 1` coefficients. A shorter `out`
drops the higher coefficients without an error. A longer `out` has zeros at the end.
`series_add` pads the shorter series with zeros. Errors are checked before any write.
Propagate errors with `?`. Finite inputs do not guarantee a finite result after overflow.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes). Zero means zero measured fixture error.

| Routine | f64 | f32 |
|---|---|---|
| `series_add` | 0 | 0 |
| `series_multiply` | 0 | 0 |

These are measured fixture results, not guarantees for all inputs. Rounding can occur
for other coefficients. The [spec](../../spec/algebra.yaml) covers lengths and ranges.

## Related

[Evaluate a series](evaluate-chebyshev-series-clenshaw.md), or
[take its derivative or integral](derivative-and-integral-of-series.md).
