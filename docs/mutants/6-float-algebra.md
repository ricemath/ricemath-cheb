Not caught before this row: 5. Killed by this row: 0. Listed as equivalent: 5.

Each mutant below changes an operator whose two operands can never give a different result.
`tests/mutants_6_float_algebra.rs` holds boundary tests for these places: they pass with the real
code and with each mutant, and they fail if a later change makes the operands overlap.
No line of `src/` changes in this row.

| Location | Mutation | Code fact |
|---|---|---|
| `src/algebra.rs:247`, `series_to_monomial`, `take(n - 1)` | `-` to `+` | `current` has exactly `n` items, so `take(n + 1)` gives the same `n` items as `take(n)`, and the zip with `previous` (length `n`) stops after `n` items of `once(0).chain(...)`, which never reaches the last item of `current` in either form. |
| `src/algebra.rs:247`, `series_to_monomial`, `take(n - 1)` | `-` to `/` | `n / 1` is `n`, and as for `+` the zip with the `n` slots of `previous` drops every item after the first `n - 1` items of `current`. |
| `src/float.rs:124`, `f64_to_f32`, `0x7f80_0000 \| payload` | `\|` to `^` | `payload` is `fraction >> 29` with a 52-bit `fraction`, so it is below `2^23` and shares no bit with `0x7f80_0000` (bits 23 to 30); XOR and OR of disjoint bits are equal. |
| `src/float.rs:132`, `f64_to_f32`, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so it shares no bit with bit 52. |
| `src/float.rs:137`, `f64_to_f32`, `sign \| magnitude` | `\|` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7fff_ffff` (NaN: `0x7f80_0000 \| payload \| 0x0040_0000`; finite: exponent field at most 1150, so `(1150 - 897) << 23` plus a significand below `2^24` stays below `0x7f80_0000 + 2^23`), so the two share no bit. |
