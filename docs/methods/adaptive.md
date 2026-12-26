# Methods: adaptive

## from_fn_adaptive

**What it calculates.** A Chebyshev series of `f` on an interval, cut to the shortest length that the sampled data support. It returns the length `L`.

**Steps that the code does.**
1. The sizes are `n = 17, 33, 65, ...` with `n_next = 2n - 1`, up to the largest size that is at most `min(coeffs.len(), MAX_LEN)`.
2. At each size, sample `f` at the second-kind points mapped onto the interval. Transform the samples to coefficients (`values_to_coeffs`).
3. Set `vscale = max |sample|` and `th = vscale * max(tol, 8 sqrt(n) EPSILON)`.
4. A size is resolved when every `|c_k|` with `k >= n/2` is at most `th`.
5. Stop at the first size that is resolved and whose previous size was resolved. `L` is one plus the largest `k` with `|c_k| > th`, or 1 if none. Set the coefficients from `L` on to 0.

**Range and errors.** See the doc comment of the function for the checks and the errors.

**Source.** The stop rule follows the idea of chopping a series at a noise level (Aurentz and Trefethen 2017). The paper was not read: `read: none`, locator missing. The function stays in the gap list.
