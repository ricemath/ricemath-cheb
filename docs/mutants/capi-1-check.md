Not caught before this row: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Result and reason |
|---|---|---|
| `capi/src/lib.rs:216`, `check` | `>` to `>=` | Killed: `check_byte_length_bound_f32` and `check_byte_length_bound_f64` require success at `isize::MAX / size_of::<T>()`, which the changed comparison rejects. |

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
