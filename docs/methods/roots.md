# Methods: roots

## roots

Real roots of a series on an interval, in rising order.

**Steps.** `d` is the largest index with `|c_k| > EPSILON max |c|`. A nonzero constant has no roots. For `d = 1` the root is `-c_0 / c_1`. Otherwise build the `d` by `d` upper Hessenberg colleague matrix: `H[1][0] = 1`, `H[k-1][k] = H[k+1][k] = 1/2`, `H[d-2][d-1] = 1/2`, and `H[j][d-1] -= c_j / (2 c_d)`. Find its eigenvalues with `hessenberg_eigenvalues`. Keep an eigenvalue when `|im| <= tau` and `-1 - tau <= re <= 1 + tau`, with `tau = 8 sqrt(EPSILON)`. Clamp the real part to `[-1, 1]`, polish with at most two Newton steps that reduce the residual and stay in `[-1, 1]`, sort, and map with `from_unit`. `work` needs `d*d + 2*d` entries, the output `d` entries.

**Source.** The colleague matrix is published in Good (1961); see also Trefethen (2013). Not read: `read: none`, locator missing. Gap.

## series_extrema

The smallest and largest value of the series on the interval. **Derivation.** A continuous function on a closed interval takes its extreme values at an end or where the derivative is 0. The derivative of a series is a series (`derivative`), and its real roots in the interval come from `roots`. **Code.** Evaluate the series at the two ends and at those roots. Equal values keep the smallest coordinate. The derivative uses the first `n` work entries and the roots use the rest.
