Before: 26 not caught; killed by this row: 14; equivalent: 12.

The locations below use the current source lines. Tests are in
`tests/mutants_3_roots_eigen.rs`. Values follow exact polynomial identities.
No fixture or production code changes are needed.

| Location | Mutation | Result and reason |
|---|---|---|
| algebra.rs:211 | `*` to `/` | Killed: `monomial_workspace_is_checked_before_writes` requires six work slots for three coefficients and checks no writes on error. |
| algebra.rs:222 | `-` to `+` | Equivalent: the zip consumes at most `n` entries, so it reads at most `n - 1` current entries after the leading zero. |
| algebra.rs:222 | `-` to `/` | Equivalent: `take(n / 1)` supplies the same first `n - 1` current entries that the zip can consume. |
| construct.rs:86 | `*` to `+` | Killed: `quotient_checks_workspace_and_overflow` requires six slots when `n = 3`, before any writes. |
| construct.rs:86 | `*` to `/` | Equivalent: the following `prefix_mut` enforces the original `2 * n` length with the same error before any writes. |
| construct.rs:134 | `||` to `&&` | Killed: `quotient_checks_workspace_and_overflow` requires an error naming `b` for overflow with a nonzero divisor. |
| eigen.rs:144 | `<` to `<=` | Equivalent: finite f64 values need at most 1023 downward scaling steps, below 4096. |
| eigen.rs:148 | `+=` to `*=` | Equivalent: the maximum reaches `[1, 2)` before the guard can stop scaling, even if the guard stays zero. |
| eigen.rs:150 (zero bound) | `>` to `>=` | Equivalent: a nonzero finite maximum stays positive under scaling, and an initially zero maximum returns before the loop. |
| eigen.rs:150 (guard bound) | `<` to `<=` | Equivalent: finite f64 values need at most 1074 upward scaling steps, below 8192. |
| eigen.rs:154 | `+=` to `*=` | Equivalent: the maximum reaches `[1, 2)` before the guard can stop scaling, even if the guard stays zero. |
| eigen.rs:364 | `||` to `&&` | Equivalent: after the nonzero sigma check, beta is nonzero and has the opposite sign to x, so the denominator cannot be zero. |
| points.rs:28 | `<` to `<=` | Killed: `odd_node_centres_have_positive_zero_bits` checks the centre's sign bit for both float types. |
| points.rs:38 | `<` to `<=` | Killed: `odd_node_centres_have_positive_zero_bits` checks the centre's sign bit for both float types. |
| roots.rs:114 | `>` to `>=` | Equivalent: a linear root in range has zero scaled residual because its slope has magnitude equal to the scale, while a clamped outside root cannot take an in-range improving Newton step. |
| roots.rs:234 | `*` to `/` | Killed: `extrema_degree_and_scale_boundaries` finds the interior minimum of epsilon times T_2. |
| roots.rs:236 | `>` to `>=` | Killed: `extrema_degree_and_scale_boundaries` accepts degree 256 before reporting short work. |
| roots.rs:250 | `>` to `>=` | Killed: `linear_extrema_leave_work_unchanged` checks that the endpoint-only path leaves work unchanged. |
| roots.rs:264 | `==` to `!=` | Equivalent: candidate coordinates are nondecreasing, so a later candidate cannot satisfy `t < result[0]`. |
| roots.rs:264 | `<` to `<=` | Killed: `extrema_keep_the_first_signed_zero_coordinate` keeps the caller's negative-zero minimum coordinate. |
| roots.rs:264 | `<` to `==` | Killed: `extrema_keep_the_first_signed_zero_coordinate` keeps the caller's negative-zero minimum coordinate. |
| roots.rs:268 | `==` to `!=` | Equivalent: candidate coordinates are nondecreasing, so a later candidate cannot satisfy `t < result[2]`. |
| roots.rs:268 | `<` to `<=` | Killed: `extrema_keep_the_first_signed_zero_coordinate` keeps the caller's negative-zero maximum coordinate. |
| roots.rs:268 | `<` to `==` | Killed: `extrema_keep_the_first_signed_zero_coordinate` keeps the caller's negative-zero maximum coordinate. |
| transform.rs:71 | `%` to `+` | Killed: `transforms_keep_exact_zero_modes` bounds the odd coefficient of a symmetric centre impulse by epsilon. |
| transform.rs:173 | `%` to `+` | Killed: `transforms_keep_exact_zero_modes` checks the bits of the first node of T_1 against minus sqrt(1/2). |

The scaling bounds also cover f32, whose exponent range is smaller.
The reflector statement applies to the scaled vectors used by the QR step;
nonfinite arithmetic does not make either zero comparison true.

The five previous timeouts have these loop limits. These are code facts,
not claims that a timeout is a passing test.

| Location | Mutation | Limit and outcome |
|---|---|---|
| eigen.rs:198, drive_qr | `-=` to `/=` | The inner scalar-deflation loop has no independent iteration limit; division by one leaves `high` unchanged and can run forever. |
| eigen.rs:216, drive_qr | `-=` to `+=` | The pair-deflation path has no independent iteration limit; increasing `high` reaches a checked slice access outside the matrix and returns an error. |
| eigen.rs:273, unreduced_start | `-=` to `/=` | The search has no independent iteration limit; division by one leaves `low` unchanged and can run forever. |
| eigen.rs:491, sort_pairs | `-=` to `/=` | The inner insertion loop has no independent iteration limit; division by one leaves `j` unchanged and can run forever. |
| roots.rs:168, insert_sorted | `-=` to `/=` | The insertion loop has no independent iteration limit; division by one leaves `j` unchanged and can run forever. |

The normal decrement makes each of these searches finite. The QR step budget
covers Francis steps, not the scalar and pair deflation paths.

Validation used cargo-mutants 27.1.0 with two workers to meet the CPU limit.
The scan of the 26 listed mutations caught 10 and missed 16 with the first
version of the tie test. A second scan caught all four tie mutations with
the final test. A separate scan also caught the linear-extrema mutation.
Thus the final tests catch 14 of the listed mutations; the remaining 12
have the equivalence reasons above. The seven new tests pass in under one
second, including their combined execution time.

The full six-file scan was started, then stopped because its rate could
not cover 972 mutations within the session limit. It completed 14 caught
mutations and one timeout before it stopped. The timeout was replacement
of `series_multiply_x` by `Ok(())`, outside the 26 listed mutations.
No completed full-scan result is claimed.

The gate passed every check before the final XLL Wine harness. That harness
could not start: Wine tried to create its server directory under the read-only
`/run/user/1000/wine` path. Writable cache directories fixed the earlier Go
cache error, but `XDG_RUNTIME_DIR` and `TMPDIR` did not redirect Wine's server
directory. The gate therefore did not reach `GATE GREEN`.
