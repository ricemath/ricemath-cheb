# Methods: algebra

All series here are sums `p(x) = sum_k c_k T_k(x)` with `T_k(cos t) = cos(k t)`. These are the starting equations.

## series_add

**Calculates.** The series of `a + b`. **Derivation.** `T_k` do not depend on the series, so `sum a_k T_k + sum b_k T_k = sum (a_k + b_k) T_k`. A missing term is 0. **Code.** `out_k = a_k + b_k`, with the shorter input padded by 0. `out.len()` must be `max(a.len(), b.len())`. Errors: nonfinite input, wrong `out` length.

## series_multiply

**Calculates.** The first `out.len()` coefficients of the product series. **Derivation.** `T_i T_j = cos(i t) cos(j t) = (cos((i+j) t) + cos((i-j) t)) / 2 = (T_{i+j} + T_{|i-j|}) / 2`. Multiply the two sums and collect the terms. **Code.** Set `out` to 0. For every `i` and `j` (outer index `i`) add `p = a_i b_j / 2` to `out[i+j]` and to `out[|i-j|]` when that index is below `out.len()`. A shorter `out` drops the high terms. The full product has `a.len() + b.len() - 1` terms.

## series_multiply_x

**Calculates.** The series of `x p(x)`. **Derivation.** `x T_0 = T_1`. For `k >= 1`, `2 cos t cos(k t) = cos((k+1) t) + cos((k-1) t)`, so `x T_k = (T_{k+1} + T_{k-1}) / 2`. **Code.** The output has `coeffs.len() + 1` slots; each `c_k` is added to the terms above. No interval scale is applied.

## series_from_monomial

**Calculates.** The Chebyshev series of `sum a_k x^k` with `x = to_unit(t)`. **Derivation.** Horner form: `p = a_0 + x (a_1 + x (a_2 + ...))`. Start with the last coefficient. At each step multiply the series by `x` (the rule of `series_multiply_x`) and add the next `a_k`. **Code.** The same steps, done in place. The conversion is ill-conditioned for large lengths.

## series_to_monomial

**Calculates.** The monomial coefficients of a Chebyshev series, in powers of `x = to_unit(t)`. **Derivation.** `T_0 = 1`, `T_1 = x`, `T_{k+1} = 2 x T_k - T_{k-1}`. Keep the monomial coefficients of the two last polynomials in two work rows. Add `c_k T_k` to the output. **Code.** The same steps. The work slice has at least `2 * coeffs.len()` entries. The conversion is ill-conditioned for large lengths.
