Mutants not caught before this row: 13. Killed by this row: 0. Listed as equivalent: 13.

# Mutants in eigen, float, algebra, construct and roots (row 8)

Source list: cargo-mutants 27.1.0 at commit 3bc316f6c3. The line and column numbers are from
that list and agree with the code at the head of this row. Each mutant below gives the same
result as the real code for every input that the public API accepts, for the reason in the last
column. The tests in `tests/mutants_8_eigen_float.rs` fix the visible behaviour at each site:

- `series_to_monomial`: exact integer coefficients of `T_0` to `T_11`, an unchanged tail of
  `work`, and the `SliceTooShort` error at `2n - 1` work slots.
- `series_quotient` (`prepare`): the `SliceTooShort` error at `n / 2`, `n` and `2n - 1` work
  slots, no change of `coeffs` or `work` on error, and success at exactly `2n` slots.
- `f64_to_f32`: the bits of the IEEE rounding of the exact decimal value at the rounding edges (overflow tie, half of
  the smallest subnormal, normal and subnormal ties), on a seeded sweep of 20 000 values, and the
  sign, quiet bit and top payload bits of NaN.
- `scale_to_unit` and `reflector`: eigenvalue bits that scale exactly with `2^e` for `e` from
  -1060 to 1023, and the `InvalidInput` error for a non-finite entry.
- `roots`: a linear root exactly at `-1` and `1`, a root inside the tolerance clamped to the end,
  a root outside the tolerance not reported, and the correctly rounded quotient inside.

## Equivalent mutants (13)

| Location | Mutation | Why the result is the same |
|---|---|---|
| src/algebra.rs:247:86 (`series_to_monomial`) | `take(n - 1)` to `take(n + 1)` | `current` has only `n` items, so `take(n + 1)` gives the same `n` items as `take(n)`, and `zip` with `previous` (`n` items) after the leading `once(ZERO)` reads only the first `n - 1` of them. |
| src/algebra.rs:247:86 (`series_to_monomial`) | `take(n - 1)` to `take(n / 1)` | `zip` with the `n` items of `previous` stops after `n` items, the first of which is the leading `ZERO`, so the last item of `take(n)` is never read. |
| src/construct.rs:91:41 (`prepare`) | `2 * n` to `2 / n` in `check_min_len` | The next line `prefix_mut("work", work, 2 * n)` returns the same `Error::SliceTooShort { name: "work", needed: 2 * n, found }` before any write, so the weaker first check changes no output. |
| src/eigen.rs:144:38 (`scale_to_unit`) | `guard < 4096` to `guard <= 4096` | `check_finite_band` rejects non-finite input and a finite `max_abs` is below `2^1024`, so the loop stops on `max_abs < 2` after at most 1024 halvings and `guard` never reaches 4096. |
| src/eigen.rs:148:15 (`scale_to_unit`) | `guard += 1` to `guard *= 1` | The halving loop stops on `max_abs < 2` after at most 1024 passes for finite input, so `guard` is never the stop condition. |
| src/eigen.rs:150:39 (`scale_to_unit`) | `max_abs > ZERO` to `max_abs >= ZERO` | `max_abs == ZERO` returns at line 139, and doubling a positive finite value never gives zero, so `max_abs` is always positive at this test. |
| src/eigen.rs:150:58 (`scale_to_unit`) | `guard < 8192` to `guard <= 8192` | Only one of the two loops runs for a given input, and the doubling loop needs at most 1074 passes to lift the smallest subnormal to 1, so `guard` stays below 8192. |
| src/eigen.rs:154:15 (`scale_to_unit`) | `guard += 1` to `guard *= 1` | The doubling loop stops on `max_abs >= 1` after at most 1074 passes for a positive finite value, so `guard` is never the stop condition. |
| src/eigen.rs:364:25 (`reflector`) | `\|\|` to `&&` | After the `sigma == ZERO` return, `norm >= sqrt(sigma) > 0` gives `beta != 0`, and `beta` has the sign opposite to `x` (or `-norm` for `x >= 0`) so `\|denom\| = \|x\| + norm > 0`: both sides are always false. |
| src/float.rs:124:21 (`f64_to_f32`) | `0x7f80_0000 \| payload` to `^` | `payload` is `fraction >> 29`, at most 23 bits (bits 0 to 22), so it has no bit in common with `0x7f80_0000` (bits 23 to 30), and `\|` equals `^` on disjoint bits. |
| src/float.rs:132:54 (`f64_to_f32`) | `fraction \| (1 << 52)` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is clear and `\|` equals `^`. |
| src/float.rs:137:25 (`f64_to_f32`) | `sign \| magnitude` to `^` | `sign` holds only bit 31 and `magnitude` is at most `0x7fff_ffff` (NaN) or `0x7f80_0000` (a carry from the largest rounded finite value), so the bits are disjoint. |
| src/roots.rs:114:18 (`roots`) | `d > 1` to `d >= 1` | For `d == 1` the root `x = -c0 / c1` is a correctly rounded quotient: with scale `s = \|c1\|` the value `c0/s + x * (c1/s)` is exactly zero, and a clamped end root has its Newton step outside `[-1, 1]` or on the same end, so `polish` returns `x` unchanged. |

## Mutants with a test run over 120 seconds (5)

A test run over 120 seconds counts as caught (TIMEOUT), not as missed. The question is whether a
loop limit stops the mutated loop.

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| src/eigen.rs:198:18 (`drive_qr`) | `high -= 1` to `high /= 1` | No. `high` does not change, so the deflation `while` loop tests the same small subdiagonal forever; the `max_steps` budget is checked only before a QR step, not in this loop. |
| src/eigen.rs:216:18 (`drive_qr`) | `high -= 2` to `high += 2` | Yes. `high` grows on this path, so `entry` soon returns `Error::SliceTooShort` past the end of `h`, and each QR step uses the `max_steps` budget; the long run comes from many QR steps, not from an endless loop. |
| src/eigen.rs:273:13 (`unreduced_start`) | `low -= 1` to `low /= 1` | No. `low` does not change, so the `while` loop has no exit when the subdiagonal at `low` is not small. |
| src/eigen.rs:491:15 (`sort_pairs`) | `j -= 1` to `j /= 1` | No. `j` does not change and the shift copies `re[j-1]` into `re[j]`, so `re[j-1] > rr` stays true forever. |
| src/roots.rs:168:11 (`insert_sorted`) | `j -= 1` to `j /= 1` | No. `j` does not change and `out[j-1] > x` stays true, so the loop runs forever. |

The four loops with no limit exist only in the mutated code. The real code decrements the index
on each pass, so each loop ends. This row changes no line of `src/`.

## Check run

A run of the command of the row, limited with `--re` to the 13 listed locations, tested 27
mutants: 13 MISSED (exactly the 13 rows of the table above) and 14 caught. The full run over the
five files has 929 mutants and needs about two hours with `-j 4`; it was not finished in this row.
