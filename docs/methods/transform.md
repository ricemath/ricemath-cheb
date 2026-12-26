# Methods: transform

## values_to_coeffs

Coefficients of the degree `n-1` interpolant at the second-kind points. With `m = n-1`: `c_k = (2/m) (-1)^k sum''_j f_j cos(pi j k / m)`, where `sum''` halves the terms `j = 0` and `j = m`, and `c_0` and `c_m` are halved again. `n = 1`: `c_0 = f_0`. O(n^2). The cosine sums are in Mason and Handscomb (2003). Not read: `read: none`, locator missing. Gap.

## values_first_to_coeffs

First-kind points: `c_k = (2/n) (-1)^k sum_j f_j cos(pi k (2j+1) / (2n))`, with `c_0` halved. Same source and state. Gap.

## coeffs_to_values

**Definition.** The value of the series at each second-kind point, in rising order: `eval_series` at each point (the inverse of `values_to_coeffs`).

## coeffs_to_values_first

**Definition.** The same at the first-kind points.

## fast_work_len

**Definition.** The work length for the fast forms and an input of length `n` (1 to 2^24): with `l = 2n`, `2 l + 4 * next_power_of_two(2 l - 1)`. Errors: `n = 0` or `n > FAST_MAX_LEN`.

## Fast forms

`values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast` and `coeffs_to_values_first_fast` calculate the same map as the plain form with an FFT in `O(n log n)`. Results agree to rounding, not bit for bit.
