# Methods: calculus

Series are `p(t) = sum_k c_k T_k(x)` with `x = (t - mid) / half`. `half` is the interval half width.

## derivative

Coefficients of `dp/dt`. Recurrence of the code: with zero terms above the degree, `d_{k-1} = d_{k+1} + 2 k c_k` for `k = N-1` down to 1. Then `d_0` is halved and all terms are divided by `half`. The last output term is 0. The recurrence is in Mason and Handscomb (2003); not read (`read: none`, locator missing). The function stays in the gap list.

## integral

Coefficients of the integral from `interval.a()` to `t`. `out` has `N + 1` entries. With absent input terms 0: `C_k = (c_{k-1} - c_{k+1}) / (2k)` for `k >= 2`, `C_1 = (2 c_0 - c_2) / 2`. `C_0 = -sum_{k>=1} (-1)^k C_k`, so the integral is 0 at the left end. All terms are multiplied by `half`. The recurrence is in Mason and Handscomb (2003); not read. The function stays in the gap list.

## definite_integral

Integral of the series over the interval. **Derivation.** With `x = cos s`, `integral_{-1}^{1} T_k dx = integral_0^pi cos(k s) sin s ds = (1/2) integral_0^pi (sin((k+1) s) - sin((k-1) s)) ds`. For even `k` this is `2 / (1 - k^2)`. For odd `k` it is 0 (for `k = 1` the integrand is `sin(2s)/2`, with integral 0). The change of variable `t = mid + half x` gives the factor `half`. **Code.** `half * sum_{k even} 2 c_k / (1 - k^2)`.

## derivative_at

Value of `dp/dt` at `t`. Equation of the spec: `sum_k k c_k U_{k-1}(x) / half`, with `U` the Chebyshev polynomials of the second kind. Units: `p/t`. Mason and Handscomb (2003) give the relation; not read. Gap.

## derivative_n

Order `m` derivative: the recurrence of `derivative`, repeated `m` times in place. Order 0 copies. `m >= coeffs.len()` gives zeros. Units: `p/t^m`. Gap (same source as `derivative`).

## integral_between

`half * (F(v) - F(u))`, with `F` the antiderivative terms `k >= 1` of `integral` made during one Clenshaw sum. Limits are in interval units; reversed limits change the sign. Units: `p*t`. Gap (same source as `integral`).

## clenshaw_curtis_weights

Weights `w_j` with `sum_j w_j f_j` equal to the integral over `[-1, 1]` of the degree `n-1` interpolant at the second-kind points. The code applies the transpose of the values-to-coefficients map to the moments `2 / (1 - k^2)` (even `k`) and 0 (odd `k`). O(n^2). Multiply by `half` for a mapped interval. The weights are discussed in Trefethen (2013); not read. Gap.

## fejer_weights

The same with the first-kind points. Gap (same source).
