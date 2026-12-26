# Methods: barycentric

Points: second kind `x_j = -cos(pi j / (n-1))`, first kind `x_j = -cos(pi (2j+1) / (2n))`, in rising order.

## barycentric_weights_second

Writes `w_j = (-1)^j`, with `w_0` and `w_{n-1}` halved when `n > 1`. For `n = 1`, `w_0 = 1`. The weights have no units. The formula is published in Berrut and Trefethen (2004). Not read: `read: none`, locator missing. The function stays in the gap list.

## barycentric_weights_first

Writes `w_j = (-1)^j sin(pi (2j+1) / (2n))`. The formula is published in Berrut and Trefethen (2004). Not read: `read: none`, locator missing. The function stays in the gap list.

## barycentric_eval

Value at `x` of the polynomial through `(x_j, f_j)` at the second-kind points. **Equation.** `p(x) = (sum_j w_j f_j / (x - x_j)) / (sum_j w_j / (x - x_j))`. **Code.** If `x` equals a point `x_j`, the result is `f_j` exactly. Otherwise the two sums are done in one pass, with points and weights computed on the fly. No allocation. **Range.** `1 <= n <= MAX_LEN`, finite values and `x`. Accuracy is stated for `x` in `[-1, 1]`. The formula is published in Berrut and Trefethen (2004); the stability is discussed in Higham (2004). Not read: `read: none`, locator missing. The function stays in the gap list.

## barycentric_eval_first

The same as `barycentric_eval`, with the first-kind points and weights. Same range and errors. The formula is published in Berrut and Trefethen (2004). Not read: `read: none`, locator missing. The function stays in the gap list.

## barycentric_derivative

Derivative `p'(x)` of the barycentric interpolant (second-kind points for `barycentric_derivative`, first-kind points for `barycentric_derivative_first`; the derivation holds for any weights). One sample gives 0.

**Derivation.** Let `N(x) = sum_j w_j f_j / (x - x_j)` and `D(x) = sum_j w_j / (x - x_j)`, so `p = N / D`. Off a node, `N' = -sum_j w_j f_j / (x - x_j)^2` and `D' = -sum_j w_j / (x - x_j)^2`. Then `p' = (N' - p D') / D = (sum_j w_j (p - f_j) / (x - x_j)^2) / D`. This is the formula of the code off a node.

At a node `x_k`, put `e = x - x_k`, `S = sum_{j != k} w_j / (x - x_j)` and `M = sum_{j != k} w_j f_j / (x - x_j)`. Then `p = (w_k f_k + e M) / (w_k + e S)`. The derivative at `e = 0` is `(M w_k - w_k f_k S) / w_k^2 = (M - f_k S) / w_k`. With `x = x_k` this is `p'(x_k) = sum_{j != k} (w_j / w_k) (f_j - f_k) / (x_k - x_j)`. This is the formula of the code at a node.

**Range.** Finite samples, 1 to `MAX_LEN`, finite `x`. Accuracy is stated on `[-1, 1]` except very near a node.
