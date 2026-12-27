# Methods: calculus

Series are `p(t) = sum_k c_k T_k(x)` with `x = (t - mid) / half`. `half` is the interval half width.

## derivative

Coefficients of `dp/dt`. Recurrence of the code: with zero terms above the degree, `d_{k-1} = d_{k+1} + 2 k c_k` for `k = N-1` down to 1. Then `d_0` is halved and all terms are divided by `half`. The last output term is 0.

**Derivation.** Put `x = cos s`. Differentiating `T_k(x) = cos(k s)` gives `T_k'(x) = k sin(k s)/sin s`. The sine difference identity gives `T'_{k+1}/(k+1) - T'_{k-1}/(k-1) = 2 T_k` for `k >= 2`. Also `T'_1 = T_0` and `T'_2 = 4 T_1`. These are polynomial identities, so they hold at the endpoints too.

Repeated use of the identity gives `T'_k = 2k (T_{k-1} + T_{k-3} + ...)`, with only positive indices in the sum, plus `k T_0` when `k` is odd. Thus the coefficient of `T_r` in `dp/dx` is `d_r = 2 sum_{k=r+1,r+3,...} k c_k` for `r >= 1`. Subtract the sum for `r+2` to obtain `d_r - d_{r+2} = 2(r+1)c_{r+1}`. For `r = 0`, the constant coefficient is instead `d_0 = sum_{k odd} k c_k = (d_2 + 2c_1)/2`. The code uses the same backward step for all indices, then halves the temporary constant coefficient. Terms above the degree are zero. Finally `dx/dt = 1/half`, so the code divides all coefficients by `half`. For one input coefficient the derivative is zero.

## integral

Coefficients of the integral from `interval.a()` to `t`. `out` has `N + 1` entries. With absent input terms 0: `C_k = (c_{k-1} - c_{k+1}) / (2k)` for `k >= 2`, `C_1 = (2 c_0 - c_2) / 2`. `C_0 = -sum_{k>=1} (-1)^k C_k`, so the integral is 0 at the left end. All terms are multiplied by `half`.

**Derivation.** From the identity `2 T_k = T'_{k+1}/(k+1) - T'_{k-1}/(k-1)` (see `derivative`), `integral T_k dx = (T_{k+1}/(k+1) - T_{k-1}/(k-1))/2` for `k >= 2`. Also `integral T_1 dx = x^2/2 = (T_2 + 1)/4`, so up to a constant it is `T_2/4`, and `integral T_0 dx = x = T_1`. Collect the coefficient of `T_k` in `sum_j c_j integral T_j`: the term `c_{k-1}` contributes `1/(2k)` and `c_{k+1}` contributes `-1/(2k)`, so `C_k = (c_{k-1} - c_{k+1})/(2k)`. For `k = 1` the `T_0` term gives `c_0` instead of `c_0/2`, which is `2 c_0` in the numerator over `2k = 2`. The constant `C_0` makes the value 0 at `x = -1`, where `T_k(-1) = (-1)^k`: `C_0 = -sum_{k>=1} (-1)^k C_k`. The change of variable `dt = half dx` gives the factor `half`.

## definite_integral

Integral of the series over the interval. **Derivation.** With `x = cos s`, `integral_{-1}^{1} T_k dx = integral_0^pi cos(k s) sin s ds = (1/2) integral_0^pi (sin((k+1) s) - sin((k-1) s)) ds`. For even `k` this is `2 / (1 - k^2)`. For odd `k` it is 0 (for `k = 1` the integrand is `sin(2s)/2`, with integral 0). The change of variable `t = mid + half x` gives the factor `half`. **Code.** `half * sum_{k even} 2 c_k / (1 - k^2)`.

## derivative_at

Value of `dp/dt` at `t`. Equation: `sum_k k c_k U_{k-1}(x) / half`, with `U` the Chebyshev polynomials of the second kind. Units: `p/t`.

**Derivation.** `T_k(cos s) = cos(k s)`, so `T_k'(x) = k sin(k s)/sin s = k U_{k-1}(x)`. Sum over `k` with the coefficients `c_k` and divide by `half` (chain rule for `x = (t - mid)/half`). Set `a_r = (r+1)c_{r+1}` and `b_r = a_r + 2x b_{r+1} - b_{r+2}`, with zero terms above the degree. In `sum_r a_r U_r`, each interior coefficient of `b_r` is `U_r - 2x U_{r-1} + U_{r-2} = 0`. The remaining terms are `b_0 U_0 + b_1(U_1 - 2x U_0) = b_0`, since `U_0 = 1` and `U_1 = 2x`. This is the value returned by the code, divided by `half`. A constant series gives zero. Polynomial continuity gives the endpoint values too.

## derivative_n

Order `m` derivative: the recurrence of `derivative`, repeated `m` times in place. Order 0 copies. `m >= coeffs.len()` gives zeros. Units: `p/t^m`.

**Derivation.** The derivative of a series of degree `N-1` is a series of degree `N-2`, with the same form. So the step of `derivative` applies again to its output. After `m` steps the factor `1/half^m` is applied, and the degree is `N-1-m`. For `m >= N` every input term has degree less than `m`, so every derivative term is zero. The code returns zeros before the repeated steps. Order zero copies the input.

## integral_between

`half * (F(v) - F(u))`, with `F` the antiderivative terms `k >= 1` of `integral` made during one Clenshaw sum. Limits are in interval units; reversed limits change the sign. Units: `p*t`.

**Derivation.** The integral from `u` to `v` is `G(v) - G(u)` with `G` any antiderivative. By the derivation of `integral`, `G = half * sum_{k>=0} C_k T_k`. The constant `C_0` is the same at both limits and cancels, so the code leaves it out. The sum `sum_{k>=1} C_k T_k(x)` is done with the Clenshaw recurrence. Swapping `u` and `v` changes the sign.

## clenshaw_curtis_weights

Weights `w_j` with `sum_j w_j f_j` equal to the integral over `[-1, 1]` of the degree `n-1` interpolant at the second-kind points. O(n^2). Multiply by `half` for a mapped interval.

**Derivation.** Let `m = n-1`. The interpolant is `sum_k c_k T_k` with `c_k` from `values_to_coeffs`. Since `integral_{-1}^{1} T_k dx = 2/(1 - k^2)` for even `k` and 0 for odd `k` (see `definite_integral`), the integral is `sum_{k even} c_k 2/(1-k^2)`. Put in `c_k = (2/m) sum''_j f_j cos(pi j k/m)` (with the half factor for `k = 0` and `k = m`) and exchange the sums. The coefficient of `f_j` is `w_j = (2/m) sum''_{k even} (2/(1-k^2)) cos(pi j k/m)`, with the half factor for the end points `j` and for the end index `k = m`. Only even `k` remain, so the rising-order factor `(-1)^k` is 1. The `k = 0` contribution inside the sum is 1. Each positive even term is `2 cos(pi j k/m)/(1-k^2)`, halved when `k = m`. The code uses these terms and the symmetry `w_j = w_{m-j}`. For `n = 1` the interpolant is constant and its single weight is 2; the code handles this with `m = 1`.

## fejer_weights

The same with the first-kind points `x_j = -cos(pi (2j+1)/(2n))`, in rising order.

**Derivation.** As for `clenshaw_curtis_weights`, with `c_k = (2/n) sum_j f_j cos(pi k (2j+1)/(2n))` and `c_0` halved (see `values_first_to_coeffs`). The weight is `w_j = (2/n) sum_{k even, k<n} (2/(1-k^2)) cos(pi k (2j+1)/(2n))`, with the `k = 0` term halved. Only even indices remain, so the rising-order factor is 1. The constant term inside the sum is 1; the code starts there and adds `2 cos(pi k (2j+1)/(2n))/(1-k^2)` for positive even `k < n`. For `n = 1` the single weight is 2.
