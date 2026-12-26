# Methods: transform

## values_to_coeffs

Coefficients of the degree `n-1` interpolant at the second-kind points. With `m = n-1`: `c_k = (2/m) (-1)^k sum''_j f_j cos(pi j k / m)`, where `sum''` halves the terms `j = 0` and `j = m`, and `c_0` and `c_m` are halved again. `n = 1`: `c_0 = f_0`. O(n^2).

**Derivation.** The points are `x_j = cos(pi j/m)`, `j = 0..m`, and `T_k(x_j) = cos(pi j k/m)`. For `0 <= k, l <= m`, `sum''_j cos(pi j k/m) cos(pi j l/m) = (1/2) sum''_j [cos(pi j (k-l)/m) + cos(pi j (k+l)/m)]`. A geometric series gives `sum''_j cos(pi j r/m) = 0` for each integer `r` that is not a multiple of `2m`, and `= m` for `r` a multiple of `2m` (the half weights at the ends make the odd and even cases agree). For `0 <= k, l <= m`, `k - l` and `k + l` are multiples of `2m` only when `k = l`, and `k + l = 2m` only when `k = l = m`; `k = l = 0` gives `m`. So the sum is 0 for `k != l`, `m` for `k = l = 0` or `k = l = m`, and `m/2` for other `k = l`. If `f_j = sum_l c_l T_l(x_j)`, multiply by `cos(pi j k/m)` and sum with `sum''`: `sum''_j f_j cos(pi j k/m) = c_k * (m or m/2)`. So `c_k = (2/m) sum''_j f_j cos(pi j k/m)`, with `c_0` and `c_m` halved again. The code orders the points in rising order, `x_j = -cos(pi j/m)`; this replaces `cos(pi j k/m)` by `(-1)^k cos(pi j k/m)`, which is the factor `(-1)^k`.

## values_first_to_coeffs

First-kind points: `c_k = (2/n) (-1)^k sum_j f_j cos(pi k (2j+1) / (2n))`, with `c_0` halved.

**Derivation.** The points are `x_j = cos(pi (2j+1)/(2n))`, `j = 0..n-1`, and `T_k(x_j) = cos(pi k (2j+1)/(2n))`. For `0 <= k, l < n`, the product-to-sum formula and the geometric series give `sum_j cos(pi k (2j+1)/(2n)) cos(pi l (2j+1)/(2n)) = 0` for `k != l`, `n/2` for `k = l > 0` and `n` for `k = l = 0`. Multiply `f_j = sum_l c_l T_l(x_j)` by `cos(pi k (2j+1)/(2n))` and sum over `j`. Then `c_k = (2/n) sum_j f_j cos(...)` for `k > 0` and `c_0 = (1/n) sum_j f_j`. The rising order of the code gives the factor `(-1)^k`, as for the second kind.

## coeffs_to_values

**Definition.** The value of the series at each second-kind point, in rising order: `eval_series` at each point (the inverse of `values_to_coeffs`).

## coeffs_to_values_first

**Definition.** The same at the first-kind points.

## fast_work_len

**Definition.** The work length for the fast forms and an input of length `n` (1 to 2^24): with `l = 2n`, `2 l + 4 * next_power_of_two(2 l - 1)`. Errors: `n = 0` or `n > FAST_MAX_LEN`.

## Fast forms

`values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast` and `coeffs_to_values_first_fast` calculate the same map as the plain form with an FFT in `O(n log n)`. Results agree to rounding, not bit for bit.
