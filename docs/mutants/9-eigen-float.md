Mutants not caught before this row: 13. Killed by this row: 0. Listed as equivalent: 13.

# Mutants in eigen, float, algebra, construct and roots (row 9)

The 13 locations are the same as in row 8 (`docs/mutants/8-eigen-float.md`). Each was checked
again against the code. `tests/mutants_9_eigen_float.rs` fixes the visible behaviour at the sites
(exact `T_5` coefficients, the `SliceTooShort` error, eigenvalue bits that scale with `2^e`,
linear roots at the ends and at the tolerance). The full run (929 mutants, about two hours with
`-j 4`) was not made in this row.

## Equivalent mutants (13)

| Location | Mutation | Why the result is the same |
|---|---|---|
| src/algebra.rs:247:86 (`series_to_monomial`) | `take(n - 1)` to `take(n + 1)` | `current` has only `n` items, and `zip` with the `n` items of `previous` after the leading `ZERO` reads at most `n - 1` of them. |
| src/algebra.rs:247:86 (`series_to_monomial`) | `take(n - 1)` to `take(n / 1)` | `zip` stops after `n` items, the first one is the leading `ZERO`, so the last item of `take(n)` is never read. |
| src/construct.rs:91:41 (`prepare`) | `2 * n` to `2 / n` in `check_min_len` | The next line `prefix_mut("work", work, 2 * n)` gives the same `SliceTooShort` error before any write. |
| src/eigen.rs:144:38 (`scale_to_unit`) | `guard < 4096` to `<= 4096` | A finite `max_abs` is below `2^1024`, so the halving loop stops on `max_abs < 2` after at most 1024 passes. |
| src/eigen.rs:148:15 (`scale_to_unit`) | `guard += 1` to `*= 1` | The halving loop ends on `max_abs < 2` first, so `guard` is never the stop condition. |
| src/eigen.rs:150:39 (`scale_to_unit`) | `max_abs > ZERO` to `>= ZERO` | Zero returns early and doubling a positive finite value never gives zero. |
| src/eigen.rs:150:58 (`scale_to_unit`) | `guard < 8192` to `<= 8192` | The doubling loop needs at most 1074 passes, so `guard` stays below 8192. |
| src/eigen.rs:154:15 (`scale_to_unit`) | `guard += 1` to `*= 1` | The doubling loop ends on `max_abs >= 1` after at most 1074 passes. |
| src/eigen.rs:364:25 (`reflector`) | `\|\|` to `&&` | After the `sigma == ZERO` return, `norm > 0` and `beta` has the sign opposite to `x`, so `beta != 0` and `denom != 0`: both sides are always false. |
| src/float.rs:124:21 (`f64_to_f32`) | `\|` to `^` on `0x7f80_0000 \| payload` | `payload` has at most 23 bits (0 to 22), disjoint from bits 23 to 30. |
| src/float.rs:132:54 (`f64_to_f32`) | `fraction \| (1 << 52)` to `^` | `fraction` is masked to 52 bits, so bit 52 is clear. |
| src/float.rs:137:25 (`f64_to_f32`) | `sign \| magnitude` to `^` | `sign` holds only bit 31 and `magnitude` is at most `0x7fff_ffff`. |
| src/roots.rs:114:18 (`roots`) | `d > 1` to `d >= 1` | For `d == 1` the root is a correctly rounded quotient, and `polish` returns it unchanged. |

## Mutants with a test run over 120 seconds (5)

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| src/eigen.rs:198:18 (`drive_qr`) | `-=` to `/=` | No. `high` stays the same, so the deflation loop does not end. |
| src/eigen.rs:216:18 (`drive_qr`) | `-=` to `+=` | Yes. `high` grows, `entry` fails past the end of `h`, and `max_steps` limits the QR steps. |
| src/eigen.rs:273:13 (`unreduced_start`) | `-=` to `/=` | No. `low` stays the same, so the `while` loop has no exit. |
| src/eigen.rs:491:15 (`sort_pairs`) | `-=` to `/=` | No. `j` stays the same, so the shift loop has no exit. |
| src/roots.rs:168:11 (`insert_sorted`) | `-=` to `/=` | No. `j` stays the same, so the loop has no exit. |

These four loops with no limit exist only in the mutated code. This row changes no line of `src/`.
