# Methods: remez

## minimax

Chebyshev coefficients of the minimax polynomial of degree `degree` of `f` on `[a, b]`; `minimax_weighted` with `w = 1`.

**Steps (spec).** Reference points `x_i = -cos(pi i / (n+1))`, `n = degree`. Weights `W_i = 1 / prod_{j != i} 2 (x_i - x_j)`. Level `E = (sum W_i f_i) / (sum (-1)^i W_i / w_i)`. The polynomial interpolates `f_i - (-1)^i E / w_i` at points `0..=n`. The extreme points of `w (p - f)` on a grid of `16 (n+2)` angles are refined by golden section. The exchange keeps `n+2` points with alternating signs and the global largest error. Stop when `max |w (p - f)| <= (1 + tol) |E| + 16 eps max |w f|`.

**Source.** The spec names a web article about the Remez algorithm. No locator is known, so the function has no ref and stays in the gap list.

## minimax_work_len

**Definition.** The length of the work slice: `7 (degree + 2) + 2`. Error `TooLarge` when `degree` exceeds the largest degree.
