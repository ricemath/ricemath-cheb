# Methods: clenshaw

## eval_series

Value `sum_{k<N} c_k T_k(x)`. The code runs the Clenshaw backward recurrence `b_k = c_k + 2 x b_{k+1} - b_{k+2}` from `k = N-1` to 1 and returns the closing step with `c_0`. Every finite `x` is accepted. The accuracy statement holds for `x` in `[-1, 1]`; outside it the value grows like `|2x|^(N-1)`. Errors: empty or too long input, nonfinite input.

**Derivation.** The polynomials obey `T_0 = 1`, `T_1 = x`, `T_{k+1} = 2 x T_k - T_{k-1}`. Set `b_N = b_{N+1} = 0` and `b_k = c_k + 2 x b_{k+1} - b_{k+2}` for `k = N-1, ..., 0`. Solve for the input: `c_k = b_k - 2 x b_{k+1} + b_{k+2}`. Then `S = sum_{k=0}^{N-1} c_k T_k = sum_k b_k T_k - 2 x sum_k b_{k+1} T_k + sum_k b_{k+2} T_k`. Shift the indices so each sum has `b_j T_{...}`: the coefficient of `b_j` for `j >= 2` is `T_j - 2 x T_{j-1} + T_{j-2}`, and this is 0 by the recurrence. The terms with `j = 1` and `j = 0` stay: `b_1 (T_1 - 2 x T_0)` and `b_0 T_0`. So `S = b_0 + b_1 (x - 2 x) = b_0 - x b_1`. The recurrence gives `b_0 = c_0 + 2 x b_1 - b_2`. Hence `S = c_0 + 2 x b_1 - b_2 - x b_1 = c_0 + x b_1 - b_2`. This is the closing step of the code. For `N = 1` both `b_1` and `b_2` are 0 and `S = c_0`.
