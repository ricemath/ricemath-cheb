# Methods: points

## chebyshev_points_first

**Definition.** `x_j = -cos(pi (2j+1) / (2n))`, `j = 0..n-1`, in rising order. These are the zeros of `T_n`. The set is symmetric to the last bit and the middle point of an odd `n` is exactly 0. Errors: `n = 0` or `n > MAX_LEN`.

## chebyshev_points_second

**Definition.** `x_j = -cos(pi j / (n-1))`, in rising order (`n = 1`: the point 0). These are the extrema of `T_{n-1}` with the ends. The ends are exactly -1 and 1, the set is symmetric to the last bit, and the middle point of an odd `n` is exactly 0.
