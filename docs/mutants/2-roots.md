Previously not caught: 42; killed: pending verification; equivalent: 1.

The packet uses old line numbers. The table uses the current code location.
Only test modules change in `src/roots.rs`.

| Location | Mutation | Reason |
|---|---|---|
| `roots`, `if d > 1` | `>` to `>=` | For degree one, the normalized linear root has zero residual inside the interval; an outside root is clamped and its Newton step cannot pass both the range and residual guards, so polishing keeps the same root. |

The new tests use exact mathematics. They do not add fixture values.
`tests/mutants_2_roots.rs` checks the degree limit, linear division,
acceptance at both tolerance limits, rejection beyond both limits, and a cubic
with dyadic roots before and after interval mapping.
The test module in `src/roots.rs` checks Newton guards, suffix shifts,
signed-zero order, and the value and derivative of an expanded quartic.
