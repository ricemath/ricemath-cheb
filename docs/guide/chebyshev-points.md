# Generate Chebyshev points of the first and second kind

Generate dimensionless Chebyshev points on `[-1, 1]`: first-kind points
(Chebyshev-Gauss zeros) or second-kind points (Chebyshev-Lobatto extrema).
Use `Interval::from_unit` to map them to a physical coordinate.

## Generate and map the points

The example prints both point sets and the mapped coordinates on `[0, 4]`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{Interval, chebyshev_points_first, chebyshev_points_second};
use std::io::Write;
// x has no unit; t is in the coordinate unit of [0, 4].
let interval = Interval::new(0.0_f64, 4.0)?;
let mut first = [0.0; 3];
let mut second = [0.0; 3];
chebyshev_points_first(&mut first)?;
chebyshev_points_second(&mut second)?;
let t = second.map(|x| interval.from_unit(x));
assert_eq!(second, [-1.0, 0.0, 1.0]);
writeln!(
    std::io::stdout(),
    "first x = {first:?}; second x = {second:?}; t = {t:?}"
)?;
Ok(())
```

## Set the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `out` | dimensionless coordinates | Length `1..=4097` (`MAX_LEN`) | `EmptySlice` or `TooLarge` |
| `a`, `b` for `Interval::new` | Same coordinate unit | Finite, `a < b`, positive half width in the type | `InvalidInput` |

## Handle errors and edge inputs

Resize `out` for `EmptySlice` or `TooLarge`. Correct the interval for `InvalidInput`.
Propagate errors with `?`, as in the example. `Error` is non-exhaustive;
include a fallback arm if you match its variants.

Points rise from left to right. First-kind points exclude the ends.
Second-kind points include both ends when the length exceeds one.
For either kind, a single point is zero. An odd length has an exact middle zero.
Keep the point kind and order when you sample a function.

## Check accuracy and precision

The [validation report](../validation-report.json) gives these largest errors
as fractions of the fixture bound (at most one passes), not absolute errors.

| Routine | f64 | f32 |
|---|---|---|
| `chebyshev_points_first` | 0.1250 | 0.1624 |
| `chebyshev_points_second` | 0.1250 | 0.1507 |

These are measured fixture results, not guarantees for all inputs.
The [spec](../../spec/chebyshev_points.yaml) uses a bound proportional to machine epsilon.
`f32` has less precision than `f64`; mapping a narrow interval far from zero can lose digits.

## Related

Use [values to coefficients](chebyshev-coefficients-from-values.md) after sampling,
or [barycentric interpolation](barycentric-interpolation.md) to evaluate the samples.
See [the function index](../../README.md#function-index) for `Interval` and point routines.
