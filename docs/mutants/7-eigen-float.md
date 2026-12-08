Mutants not caught before this row: 13. Killed by this row: 0. Listed as equivalent: 13.

# Mutants in eigen, float, algebra, construct and roots

Source list: cargo-mutants 27.1.0 at commit 0ee2016e9d. The line and column numbers below are
from that list. Each mutant gives the same result as the real code for every input that the
public API accepts, for the reason in the last column. The new tests in
`tests/mutants_7_eigen_float.rs` keep the visible behaviour at these sites fixed (bits of a
linear root, exact eigenvalues after power-of-two scaling), but they cannot kill these mutants.

## Equivalent mutants (13)

| Location | Mutation | Why the result is the same |
|---|---|---|
| src/algebra.rs:247:86 (`series_to_monomial`) | `n - 1` to `n + 1` in `.take(n - 1)` | `current` has `n` items, `zip` with `previous` (`n` items) stops after `n` items, and the `once(ZERO)` head means only the first `n - 1` items of `current` are read, so `take(n + 1)` reads the same items. |
| src/algebra.rs:247:86 (`series_to_monomial`) | `n - 1` to `n / 1` in `.take(n - 1)` | Same reason: `take(n)` and `take(n - 1)` feed the same first `n - 1` items to a `zip` that stops at `n` items, one of which is the leading `ZERO`. |
| src/construct.rs:91:41 (`prepare`) | `2 * n` to `2 / n` in `check_min_len` | The next line `prefix_mut("work", work, 2 * n)` returns the same `Error::SliceTooShort { name: "work", needed: 2 * n, found }` when the slice is short, so a weaker first check changes no output. |
| src/eigen.rs:144:38 (`scale_to_unit`) | `guard < 4096` to `guard <= 4096` | `check_finite_band` rejects non-finite input, and a finite `max_abs` is below `2^1024`, so the loop stops after at most 1024 halvings and `guard` never reaches 4096. |
| src/eigen.rs:148:15 (`scale_to_unit`) | `guard += 1` to `guard *= 1` | The loop stops on `max_abs < 2` after at most 1024 halvings of a finite value, so the guard is never the stop condition. |
| src/eigen.rs:150:39 (`scale_to_unit`) | `max_abs > ZERO` to `max_abs >= ZERO` | `max_abs == ZERO` returns early at line 141, and doubling a positive value never gives zero, so `max_abs` is always positive here. |
| src/eigen.rs:150:58 (`scale_to_unit`) | `guard < 8192` to `guard <= 8192` | Only one of the two loops runs; the second needs at most 1074 doublings to lift the smallest subnormal to 1, so `guard` stays far below 8192. |
| src/eigen.rs:154:15 (`scale_to_unit`) | `guard += 1` to `guard *= 1` | The loop stops on `max_abs >= 1` after at most 1074 doublings of a positive finite value, so the guard is never the stop condition. |
| src/eigen.rs:364:25 (`reflector`) | `\|\|` to `&&` | After the `sigma == ZERO` return, `norm >= sqrt(sigma) > 0`, so `beta != 0` and `\|denom\| = \|x\| + norm > 0`: both sides are always false, so `\|\|` and `&&` agree. |
| src/float.rs:124:21 (`f64_to_f32`) | `0x7f80_0000 \| payload` to `^` | `payload` is `fraction >> 29`, at most 23 bits, so it has no bit in common with `0x7f80_0000`, and `\|` equals `^` for disjoint bits. |
| src/float.rs:132:54 (`f64_to_f32`) | `fraction \| (1 << 52)` to `^` | `fraction` is masked to 52 bits, so bit 52 is clear and `\|` equals `^`. |
| src/float.rs:137:25 (`f64_to_f32`) | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (NaN) or `0x7f80_0000` (rounded finite), so the bits are disjoint. |
| src/roots.rs:114:18 (`roots`) | `d > 1` to `d >= 1` | For `d == 1` the scale is `\|c1\|`, so `polish` sees `p(x) = c0/s + x * (c1/s) = 0` exactly at `x = -c0/c1` (rounding is symmetric in sign), and a clamped root outside `[-1, 1]` has its Newton step outside `[-1, 1]` or at the same end, so `polish` returns `x` unchanged. A hand mutation and a 200 000-case search found no difference. |

## Mutants with a test run over 120 seconds (5)

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| src/eigen.rs:198:18 (`drive_qr`) | `high -= 1` to `high /= 1` | No. `high` does not change, so the deflation `while` loop tests the same small subdiagonal forever; the step budget is checked only before a QR step, not in this loop. |
| src/eigen.rs:216:18 (`drive_qr`) | `high -= 2` to `high += 2` | Yes, indirectly. `high` only grows on this path, so `entry` soon returns `Error::SliceTooShort` past the end of `h`; any QR step uses the `max_steps` budget. The long run comes from QR steps on unrelated blocks, not from an endless loop. |
| src/eigen.rs:273:13 (`unreduced_start`) | `low -= 1` to `low /= 1` | No. `low` does not change, so the `while` loop has no exit when the subdiagonal at `low` is not small. |
| src/eigen.rs:491:15 (`sort_pairs`) | `j -= 1` to `j /= 1` | No. `j` does not change and the shift copies `re[j-1]` into `re[j]`, so `re[j-1] > rr` stays true forever. |
| src/roots.rs:168:11 (`insert_sorted`) | `j -= 1` to `j /= 1` | No. `j` does not change and `out[j-1] > x` stays true, so the loop runs forever. |

The four loops with no limit exist only in the mutated code: the real code decrements the
index on each pass, so each loop ends. No change to `src/` is made by this row.
