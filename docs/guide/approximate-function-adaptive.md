# Approximate a function by a Chebyshev series to a tolerance

Approximate a function on `[a, b]` by a Chebyshev series (Chebyshev interpolation at
second-kind points, also called Chebyshev-Lobatto points) with adaptive length.
The coefficients have the unit of the function. `from_fn_adaptive` chooses the length;
`from_fn` uses the length that you give.

## Approximate t squared on an interval

The example approximates the dimensionless `f(t) = t^2` on `[0, 2]`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{Interval, eval_series_on, from_fn, from_fn_adaptive};
use std::io::Write;
// Dimensionless f(t) = t^2 on [0, 2].
let interval = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0; 33];
let mut work = [0.0; 33];
let len = from_fn_adaptive(|t| t * t, interval, 1e-12, &mut coeffs, &mut work)?;
let series = coeffs.get(..len).ok_or("length")?;
let y = eval_series_on(interval, series, 1.5)?;
assert_eq!(len, 3);
assert!((y - 2.25).abs() < 1e-12);
let mut fixed = [0.0; 3];
from_fn(|t| t * t, interval, &mut fixed, &mut work)?;
assert!((eval_series_on(interval, &fixed, 1.5)? - 2.25).abs() < 1e-12);
writeln!(std::io::stdout(), "length = {len}; p(1.5) = {y}")?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f` | Returns the output quantity unit | Finite at every sample | `InvalidInput` with name `"f"` |
| `interval` | Coordinate unit of `t` | Finite, `a < b`, positive half width in the type | `Interval::new` gives `InvalidInput` |
| `tol` (adaptive) | Dimensionless, relative to the largest sample size | Finite, `0 < tol < 1` | `InvalidInput` |
| `coeffs` (adaptive) | Output quantity unit | At least 33 entries; at most 4097 are used | `SliceTooShort` |
| `coeffs` (`from_fn`) | Output quantity unit | Length `1..=4097` | `EmptySlice` or `TooLarge` |
| `work` | Output quantity unit | Adaptive: at least the largest size that fits; `from_fn`: at least the length of `coeffs` | `SliceTooShort` |

## Choose the length and handle NoConvergence

`from_fn_adaptive` tries the sizes 17, 33, 65, ... up to the capacity of `coeffs`.
It stops when two sizes in a row are resolved to `tol`, and returns the length `L`.
Use only `coeffs[..L]`; the later entries are zero. The threshold is never below
`8 * sqrt(n) * EPSILON` times the largest sample size, where `n` is the number of samples.
The rule is the crate's own rule ([PLAN design points](../../PLAN.md#design-points), C8),
not the rule of Aurentz and Trefethen (2017), "Chopping a Chebyshev series".

`NoConvergence` means that no pair of sizes resolved within the capacity. Give a longer
`coeffs` and `work`, use a larger `tol`, or split the interval where the function is not smooth.
The function is sampled again at each size. A feature between the samples can be missed.
Propagate errors with `?`. If you match `Error`, include a fallback arm.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes), not a relative error or a digit count.

| Routine | f64 | f32 |
|---|---|---|
| `from_fn` | 0.008211 | 0.01390 |
| `from_fn_adaptive` | 0.2500 | 0.2499 |

These are measured fixture results, not guarantees for all inputs. `tol` is a stop rule,
not an error bound. The specs are [from_fn](../../spec/from_fn.yaml) and
[from_fn_adaptive](../../spec/from_fn_adaptive.yaml).

## Related

[Evaluate the series](evaluate-chebyshev-series-clenshaw.md),
[take its derivative or integral](derivative-and-integral-of-series.md), or
[find its real roots](real-roots-of-series.md).
