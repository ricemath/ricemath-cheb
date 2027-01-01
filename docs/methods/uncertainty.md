# Methods: uncertainty

## linear-error-propagation

For `y = A x` with independent errors `std_j` of `x_j`, the variance of a sum of independent terms is the sum of the variances, and `var(a z) = a^2 var(z)`. So `var(y_k) = sum_j (A_kj std_j)^2` (exact, no covariance). The value part is the value of the plain function, with the same bits. `std_dev` has one entry per sample or one entry for all; each entry is finite and not negative.

- `values_to_coeffs_u`: `A_kj = (2/m) (-1)^k w_j cos(pi j k / m)` with `m = n-1`; the code uses `r = (k j) mod 2m`, `w_j = 1/2` at `j = 0` and `j = m`, and the factor `2/m` halved at `k = 0` and `k = m` (`(-1)^k` drops out of the square). `n = 1`: the output std is `std_0`.
- `coeffs_to_values_u`: the kernel is `T_k(x_j)`.
- `eval_series_u`: the kernel is `T_k(x)`, built by the recurrence `T_{k+1} = 2 x T_k - T_{k-1}`. The result is `(value, sqrt(sum_k (T_k(x) std_k)^2))`.

## amplitude_phase

Amplitude and phase of `re + i im`, with standard deviations. **Derivation.** `amp = sqrt(re^2 + im^2)`, so `d amp / d re = re / amp` and `d amp / d im = im / amp`. `phase = angle(re, im)`, so `d phase / d re = -im / amp^2` and `d phase / d im = re / amp^2`. First-order propagation with independent errors: `amp_std = sqrt((re re_std)^2 + (im im_std)^2) / amp` and `phase_std = sqrt((re im_std)^2 + (im re_std)^2) / amp^2`. **Code.** `phase = acos(re / amp)` with the sign of `im` (the spec text says `atan2(im, re)`; the code decides). Error `InvalidInput` when `re` or `im` is not finite, a std is negative or not finite, or `amp <= sqrt(re_std^2 + im_std^2)`.

## series_add_u

For independent coefficient errors, each output has variance
`a_std[k]^2 + b_std[k]^2`. A missing coefficient has zero variance.
The derivative with respect to either present coefficient is one.
The value calls `series_add`, so its bits stay the same.
The deviation calculation scales the sum of squares to avoid intermediate overflow.
Only marginal deviations are returned. The two input lists must be independent.

## definite_integral_u

The interval has no uncertainty. The integral is a weighted sum of coefficients.
The derivative with respect to coefficient `k` is
`2 * half_width / (1 - k*k)` for even `k`, and zero for odd `k`.
For independent errors the variance is the sum of the squared weighted deviations.
The value calls `definite_integral`, so its bits stay the same.
The deviation calculation scales the sum of squares to avoid intermediate overflow.
