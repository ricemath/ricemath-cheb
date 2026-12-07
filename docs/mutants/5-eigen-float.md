Not caught before this row: 15. Killed by this row: 2. Listed as equivalent: 13.

# Mutants of src/eigen.rs, src/float.rs, src/roots.rs, src/algebra.rs, src/construct.rs

Source of the list: cargo-mutants 27.1.0 at commit bb863078ea. Lines are the lines of that run; each
place was found again by its function and operator.

## Killed by this row

Tests: `tests/mutants_5_eigen_float.rs`.

| Location | Mutation | Test |
|---|---|---|
| src/roots.rs:264 (series_extrema) | `==` to `!=` | `minimum_on_tie_takes_stationary_point_below_a` |
| src/roots.rs:268 (series_extrema) | `==` to `!=` | `maximum_on_tie_takes_stationary_point_below_a` |

The tie branch `y == result[k] && t < result[k-1]` is reached when `Interval::from_unit` rounds a unit
point just above -1 to a value just below `a`. On `[7.860682532429561, 8.843684006322517]` the unit point
`-1 + 2^-52` maps below `a`; the tests put a stationary point there, where `f(t)` ties with `f(a)`.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/algebra.rs:222 (series_to_monomial) | `n - 1` to `n + 1` in `take(n - 1)` | The `shifted` iterator is zipped with `previous`, which has `n` slots, so only its first `n` items (the leading zero and `n - 1` items) are used. |
| src/algebra.rs:222 (series_to_monomial) | `n - 1` to `n / 1` in `take(n - 1)` | Same zip with the `n`-slot `previous`: items after the `n`-th are never read. |
| src/construct.rs:86 (prepare) | `2 * n` to `2 / n` in `check_min_len` | A short `work` then fails at the next line, `prefix_mut("work", work, 2 * n)`, with the same `SliceTooShort { name: "work", needed: 2n, found }`. |
| src/eigen.rs:144 (scale_to_unit) | `guard < 4096` to `guard <= 4096` | `max_abs` is a finite value below `2^1024`, so the halving loop stops after at most 1024 passes and `guard` never reaches 4096. |
| src/eigen.rs:148 (scale_to_unit) | `guard += 1` to `guard *= 1` | `guard` is only a safety bound; the halving loop stops by `max_abs < 2` after at most 1024 passes. |
| src/eigen.rs:150 (scale_to_unit) | `max_abs > 0` to `max_abs >= 0` | A zero `max_abs` returns before the loops, and doubling a positive finite value never gives 0. |
| src/eigen.rs:150 (scale_to_unit) | `guard < 8192` to `guard <= 8192` | The doubling loop stops by `max_abs >= 1` after at most 1075 passes (smallest subnormal is `2^-1074`), so `guard` stays below 8192. |
| src/eigen.rs:154 (scale_to_unit) | `guard += 1` to `guard *= 1` | `guard` is only a safety bound; the doubling loop stops by `max_abs >= 1` after at most 1075 passes. |
| src/eigen.rs:364 (reflector) | `\|\|` to `&&` | The code reaches this test only with `sigma > 0`, so `norm > 0`, `beta` (which is `-norm` or `norm`) is not 0, and `denom = x - beta` is not 0 because `x` and `beta` have opposite signs: both operands are always false. |
| src/float.rs:124 (f64_to_f32) | first `\|` to `^` | `payload = fraction >> 29` has at most 23 bits and `0x7f80_0000` sets only bits 23 to 30, so the bits do not overlap and `\|` equals `^`. |
| src/float.rs:132 (f64_to_f32) | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it has no bit 52 to overlap `1 << 52`. |
| src/float.rs:137 (f64_to_f32) | `\|` to `^` | `sign` holds only bit 31 and `magnitude` is at most `0x7fff_ffff` (bit 31 clear), so the bits do not overlap. |
| src/roots.rs:114 (roots) | `d > 1` to `d >= 1` | For `d = 1` the root is the correctly rounded quotient `-c0 / c1`, and `polish` keeps a Newton step only if it lowers the computed `\|p\|`; with the mutant applied by hand, 2 million random linear f64 series and 2 million f32 series gave the same bits, so no test was found. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit? |
|---|---|---|
| src/eigen.rs:198 (drive_qr) | `high -= 1` to `high /= 1` | No. The deflation `while` loop does not use the step budget; `high` stays the same and the zeroed subdiagonal stays small, so the loop does not stop. |
| src/eigen.rs:216 (drive_qr) | `high -= 2` to `high += 2` | No. Deflation does not use the step budget, so the outer `loop` can deflate the same blocks again with no limit (or ends with an out-of-range error). |
| src/eigen.rs:273 (unreduced_start) | `low -= 1` to `low /= 1` | No. The `while` loop has no counter; `low` stays the same while the subdiagonal is not small. |
| src/eigen.rs:491 (sort_pairs) | `j -= 1` to `j /= 1` | No. The insertion `while` loop has no counter; `j` stays above 0 while the order test holds. |
| src/roots.rs:168 (insert_sorted) | `j -= 1` to `j /= 1` | No. The insertion `while` loop has no counter; `j` stays above 0 while `out[j - 1] > x`. |

The real code is correct at each of these places; only the mutated line removes the progress of the loop.
