Previously not caught: 42; killed: 41 (40 caught, 1 timeout); equivalent: 1.

The packet uses old line numbers. The table uses the current code location.
Only test modules change in `src/roots.rs`.

| Location | Mutation | Reason |
|---|---|---|
| `src/roots.rs:114:18`, `roots` (packet line 112) | `>` to `>=` | For degree one, the normalized linear root has zero residual inside the interval; an outside root is clamped and its Newton step cannot pass both the range and residual guards, so polishing keeps the same root. |

The new tests use exact mathematics. They do not add fixture values.
`tests/mutants_2_roots.rs` checks the degree limit, linear division,
acceptance at both tolerance limits, rejection beyond both limits, and a cubic
with dyadic roots before and after interval mapping.
The test module in `src/roots.rs` checks Newton guards, suffix shifts,
signed-zero order, and the value and derivative of an expanded quartic.

The insertion mutation at `src/roots.rs:168:11` changes `-=` to `/=`.
It divides the index by one. The index does not decrease, so the new insertion
test makes the mutant loop until the 20-second mutation timeout. The correct
test completes in less than 0.1 seconds. This timeout counts as detection.

Validation uses cargo-mutants 27.1.0. The packet check selects all 42 listed
mutations by their location and replacement operator. It runs the library unit
tests and `tests/mutants_2_roots.rs` with two workers. The broader sweep also
runs `tests/roots.rs` and `tests/extrema.rs`.
The full project gate exits zero and ends with `GATE GREEN`.
Its cache path was set under `target/` because the default staticcheck cache
is read-only. No tracked build configuration changed.

The packet run completed: 42 tested, 40 caught, one timeout, and one missed.
The missed mutation is the equivalent case in the table.
The broader sweep of all 188 mutations did not finish within this session.
Its incomplete results do not supply the counts in the first line.
