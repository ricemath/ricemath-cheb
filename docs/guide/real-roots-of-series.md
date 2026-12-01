# Find the real roots of a Chebyshev series

Find the real roots (zeros) of a Chebyshev series on `[a, b]` as eigenvalues of the
colleague matrix (Good 1961), with a Francis double-shift QR iteration. The roots have the
coordinate unit of the interval and come in rising order.

## Solve p(t) = 0 on an interval

The example finds the roots of the series `0.25 T_0 + 0.5 T_2` mapped to `[0, 4]`.
Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_cheb::{Interval, roots};
use std::io::Write;
// Dimensionless x^2 - 1/4 mapped to [0, 4]; the roots are t = 1 and t = 3.
let interval = Interval::new(0.0_f64, 4.0)?;
let coeffs = [0.25, 0.0, 0.5];
let mut out = [0.0; 2];
let mut work = [0.0; 8]; // d * d + 2 * d for degree d = 2
let count = roots(interval, &coeffs, &mut out, &mut work)?;
let found = out.get(..count).ok_or("count")?;
assert_eq!(count, 2);
for (root, expected) in found.iter().zip([1.0, 3.0]) {
    assert!((root - expected).abs() < 1e-12);
}
writeln!(std::io::stdout(), "roots = {found:?}")?;
Ok(())
```

## Set the inputs

The degree `d` is the largest index with `|c_k| > EPSILON * max |c|`.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `coeffs` | Unit of `p` | Finite, length `1..=4097`, not all zero | `InvalidInput`, `EmptySlice`, or `TooLarge` |
| degree `d` | Count | At most 256 | `TooLarge` |
| `interval` | Coordinate unit of `t` | Finite, `a < b`, positive half width in the type | `Interval::new` gives `InvalidInput` |
| `out` | Coordinate unit of `t` | At least `d` entries | `SliceTooShort` |
| `work` | Not used by the caller | At least `d * d + 2 * d` entries | `SliceTooShort` |

## Read the count and watch for double roots

Only the first `count` entries of `out` are written. A nonzero constant has no roots.
An eigenvalue is kept as a real root if its imaginary part and its distance outside
`[-1, 1]` are at most `8 * sqrt(EPSILON)`. There is no accuracy or count promise for a
double root. Roots of an approximation are not always roots of the original function.
The eigenvalue iteration can return `NoConvergence`. Propagate errors with `?`.

## Compute eigenvalues of an upper Hessenberg matrix

`hessenberg_eigenvalues` computes all eigenvalues of a real upper Hessenberg matrix of
order `n` (at most 256) by the Francis QR step (Francis 1961). The matrix `h` is row major
and is overwritten. `re` and `im` receive the real and imaginary parts. It does not accept
a general dense matrix: entries below the first subdiagonal are set to zero.

## Check accuracy and precision

The [validation report](../validation-report.json) gives the largest error divided
by each fixture bound (at most one passes), not a relative error or a digit count.

| Routine | f64 | f32 |
|---|---|---|
| `roots` | 0.001418 | 0.004167 |
| `hessenberg_eigenvalues` | 0.03276 | 0.01096 |

These are measured fixture results, not guarantees for all inputs. The specs are
[roots](../../spec/roots.yaml) and
[hessenberg_eigenvalues](../../spec/hessenberg_eigenvalues.yaml).

## Related

[Approximate a function](approximate-function-adaptive.md) and then find where it is zero.
To find extrema, [differentiate the series](derivative-and-integral-of-series.md) and
find the roots of the derivative.
