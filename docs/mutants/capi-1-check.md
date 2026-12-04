Not caught before this row: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Result and reason |
|---|---|---|
| `capi/src/lib.rs:216`, `check` | `>` to `>=` | Killed: `check_byte_length_bound_f32` and `check_byte_length_bound_f64` require success at `isize::MAX / size_of::<T>()`, which the changed comparison rejects. |

The two bound tests were present on the current base.
This row extends them to check that success clears dirty error details.
The tests are in the `#[cfg(test)]` module of `capi/src/lib.rs`.
They check the bound, the length below it, the length above it, and null pointers.
They check the error field and reason above the bound.
No equivalent mutant is listed.

A C API test cannot safely pass a short allocation with this length.
The exported routines form a slice after `check` succeeds.
The unit tests call the safe helper and never form or access that slice.
They need no large allocation and no unsafe code.

Given a nonnull pointer and the maximum element count whose bytes fit in
`isize`, when `check` runs, then it accepts the length for both float types.
The two named unit tests prove this criterion.

Given live output storage, when the C point functions receive lengths 0, 1,
MAX_LEN, and MAX_LEN + 1, then their codes, output bits, and error details
match the core result. `slice_boundaries_f64` and `slice_boundaries_f32` in
`capi/tests/mutants_1_check.rs` prove this criterion. They also check null
pointers at length 1 and at the byte bound.

Given each kind from 0 through 9 and each encoded argument position from
none through 6, when the exported helpers decode the code, then the kind
and name match the exact expected values. `exported_kind_names` in
`capi/tests/mutants_1_check.rs` proves this criterion.

The existing `detail_text_boundaries` unit test checks truncation and the
final nul at the exact field and reason buffer lengths.

Both full runs with cargo-mutants 27.1.0 tested 51 mutants: 46 caught,
five unviable, zero missed, and zero timeouts. The requested line 216
comparison mutant is caught in both runs.

The workspace tests pass. The project gate exits 0 and ends with
`GATE GREEN`. The gate uses `XDG_CACHE_HOME` under `target/gate-cache`
to keep cache writes in the checkout. The gate skips checks that need
Rust targets which are not installed.
