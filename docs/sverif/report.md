# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base: bb863078ea324c23553cd21b2481feeaea3cd4b7. Oracle: mpmath 1.4.1 in target/sverif-venv (the pinned 1.3.0 was not available; one download only). Route X (upstream): SKIPPED, no upstream source or numpy available offline; the upstream column of fresh_points.tsv is `-`.

Scope of this run: the session had 30 turns. Only the statements marked yes were checked. Every other statement is SKIPPED (finding F1). No statement was found wrong.

| Id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18 | SKIPPED | not checked in this session (see F1) |
| D2.1 | yes | fresh_points.tsv rows chebyshev_points_first/second, f64 and f32, within 4 eps (tests/sverif.rs fresh_points_*) |
| D2.2 | SKIPPED | not checked in this session (see F1) |
| D2.3 | yes | fresh eval_series_on rows on [-1,1], [0,4], [1000,1001] within 16 eps (csum+dterm) |
| D2.4, D2.5, D2.6 | SKIPPED | not checked in this session (see F1) |
| D2.7 | yes | fresh definite_integral rows only (derivative and integral not checked) |
| D2.8 | yes | fresh series_multiply prefixes, lengths 3..13, within 16 eps csum |
| D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D3.1, D3.2, D3.3, D3.4 | SKIPPED | not checked in this session (see F1) |
| D3.5 | yes | tests/sverif.rs dod_edges_*: equal, reversed, NaN, infinite endpoints are errors |
| D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D3.24, D3.25, D3.26 | SKIPPED | not checked in this session (see F1) |
| D4.1 | yes | tests/sverif.rs points_properties_*: rising and antisymmetric for n=2,3,16,33,100 |
| D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D7.1, D7.2, D7.3, D7.4, D7.5 | SKIPPED | not checked in this session (see F1) |
| D7.6 | yes | fresh_points.tsv drops any row whose numbers all lie in one fixture row |
| D7.7 | yes | tools/gate.sh run with run-local folders, see below |
| D7.8, D7.9 | SKIPPED | not checked in this session (see F1) |

## Other checks

- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` printed nothing.
- Docs: `python3 -I tools/lint/check_fn_docs.py` printed `function docs: ok`. A read of each doc: SKIPPED.
- API list: `cargo public-api` is not installed: SKIPPED. Coverage: `cargo llvm-cov` is installed but was not run: SKIPPED (not correctness evidence).
- Bindings (D5): replay tests were not read: SKIPPED.
- Gate: `XDG_CACHE_HOME=<run-local> bash tools/gate.sh` exits 0, last line GATE GREEN. With a TMPDIR inside the source tree, matlab/tests/test_pkg.m fails (`out_dir must be outside the source tree`), so the run-local TMPDIR advice of the row cannot be used.
- `cargo test --offline --test sverif`: 8 passed, 0 ignored. `-- --ignored` runs no test: no finding of grade C, D or F.

## Findings

F1 (grade B): SKIPPED statements. All statements marked SKIPPED above; reasons: turn budget (D1.x, D2.2, D2.4-D2.6, D2.9-D2.16, D3.x except D3.5, D4.x except D4.1, D5.x, D6.x, D7.x except D7.6 and D7.7), route X upstream missing, mpmath 1.4.1 instead of 1.3.0, public-api and coverage tools not run.

## F1 follow-up 2: bindings (D5) and docs (D6) read

Read of the replay tests on the base. Fixture replay (`tests/fixtures/*.tsv`) covers only the 21 original functions. The later functions have spot checks only. Each name below is not covered by the replay of that binding.

- C replay (`capi/tests/replay.rs`): not replayed: `series_multiply_x`, `series_from_monomial`, `series_to_monomial`, `derivative_at`, `derivative_n`, `integral_between`, `clenshaw_curtis_weights`, `fejer_weights` (both precisions; `capi/tests/more_series.rs` has spot checks). Helpers `rm_cheb_error_kind`, `rm_cheb_error_kind_name`, `rm_cheb_status_name`, `rm_cheb_version`, `rm_cheb_error_detail`: no replay test (D5.4 only).
- Node (`wasm/tests/replay.mjs`): fixture replay covers the 21 originals; the 13 later names are one spot row each, not a fixture replay. Error variants other than status 5 (`EmptySlice`) are not asserted in this file.
- Python (`python/tests/test_replay.py`): the 21 originals replay. `series_multiply_x`, `series_from_monomial`, `series_to_monomial`, `derivative_at`, `derivative_n`, `integral_between`, `clenshaw_curtis_weights`, `fejer_weights` have spot checks in `test_part3.py` only. `barycentric_derivative`, `barycentric_derivative_first`, `series_extrema`, `series_quotient`, `series_compose` are not in `__init__.pyi`: pending, not a defect (D5.1). Error classes with no test: `TooLargeError`, `SliceTooShortError`, `NoConvergenceError`, `NullPointerError`, `PanicError`, `UnknownError`.
- Go pure (`go/replay_test.go`) and Go cgo (`go/cgo/chebcgo_test.go`): not read in depth; cgo compares each call with pure Go, and no fixture replay of the later functions was found. Go error variants checked in cgo: `InvalidInputError` only by name; `TooLargeError`, `LengthMismatchError`, `SliceTooShortError`, `EmptySliceError`, `NoConvergenceError` are not named in its tests.
- D5.18 (shared input stream across bindings): no such test exists. Not covered.

Read of the public docs in `src/*.rs` (42 public functions, by a text scan of the doc comment). Result per item: units, f32 rule, citation. A citation counts yes when the item doc or the module doc has a Source line. Modules with a module Source line: `barycentric`, `clenshaw`, `eigen`, `points`, `transform`.

- Units no: `series_add`, `series_multiply`, `barycentric_derivative`, `barycentric_derivative_first`, `clenshaw_curtis_weights`, `fejer_weights`, `series_quotient`, `series_compose`.
- f32 rule no: `series_add`, `series_multiply`, `series_multiply_x`, `series_from_monomial`, `series_to_monomial`, `barycentric_weights_second`, `barycentric_eval`, `barycentric_derivative`, `derivative`, `integral`, `definite_integral`, `derivative_at`, `derivative_n`, `integral_between`, `clenshaw_curtis_weights`, `from_fn`, `series_quotient`, `series_compose`, `unit`, `a`, `b`, `mid`, `half_width`, `from_unit`, `to_unit`, `chebyshev_points_first`, `series_extrema`, `values_to_coeffs`, `values_first_to_coeffs`, `coeffs_to_values_first`.
- Citation no (item and module): every function of `adaptive`, `algebra`, `calculus`, `construct`, `interval`, `roots`.
- Binding helper docs (C header, `cheb.d.ts`, Go, Python) were not scanned: SKIPPED.
- The scan is a text match, not a read of each sentence. It can miss a rule worded in other terms.

## Tools that were missing

- mpmath (not in the repository; installed into target/sverif-venv from one download), numpy, upstream source, cargo public-api.


## SVERIF-FIX-1 addendum

mpmath, sympy and numpy are not installed on this machine, and there was no network. The generator `tools/sverif/fresh_points.py` could not run. No fresh row was added, and no fixture value was typed. D2.2, D2.4 to D2.6, D2.9 to D2.16, D3.1 to D3.4 and D3.6 to D3.25 stay SKIPPED (F1 stays open).

| Id | Result | Evidence |
|---|---|---|
| D3.26 | yes | tests/sverif.rs error_variants_c3: InvalidInput, TooLarge, EmptySlice, LengthMismatch, SliceTooShort and NoConvergence are each triggered by a public call; name and fields match C3. |

SVERIF: B 2026-12-06 bb863078ea324c23553cd21b2481feeaea3cd4b7
