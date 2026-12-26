# Methods: construct

## from_fn

**Definition.** The series of degree `n-1` that equals `f` at the `n` second-kind points mapped onto the interval. **Code.** Sample `f` at the points in rising order (`n = 1`: the midpoint). `f` is called exactly `n` times. Store the samples in `work[..n]`, then call `values_to_coeffs`. O(n^2), no allocation.

## series_quotient

**Definition.** The series of `a / b` as the interpolant at the `n` second-kind points. **Code.** Sample `a(x_k) / b(x_k)` with two Clenshaw sums at each point, then `values_to_coeffs`. `work` has at least `2n` entries. Error `InvalidInput` (name `b`) at a sample with `b = 0` or a nonfinite quotient. An error leaves `coeffs` unchanged.

## series_compose

**Definition.** The series of `f(g(x))` as the interpolant at the second-kind points, with `|g| <= 1` at each point. **Code.** As `series_quotient` with `f(g(x_k))`. Error `InvalidInput` (name `g`) at a sample with `|g(x_k)| > 1`.
