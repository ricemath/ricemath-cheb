# Methods: clenshaw

## eval_series

Value `sum_{k<N} c_k T_k(x)`. The code runs the Clenshaw backward recurrence `b_k = c_k + 2 x b_{k+1} - b_{k+2}` from `k = N-1` to 1 and returns the closing step with `c_0`. Every finite `x` is accepted. The accuracy statement holds for `x` in `[-1, 1]`; outside it the value grows like `|2x|^(N-1)`. Errors: empty or too long input, nonfinite input. The method is published in Clenshaw (1955); see also Mason and Handscomb (2003). Not read: `read: none`, locator missing. Gap.
