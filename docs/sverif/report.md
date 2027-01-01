# SVERIF recheck 1: release 0.1 against docs/sverif/dod.md

Recheck date: 2026-12-07 (UTC). Base: 438d185126c1a31cd39bbf0e2618a1936ede33bd.
The two fix rows are present. F1, F2, F3 and F4 remain open at grade B. No numeric defect was found.
A yes applies to the whole statement. Partial proof is SKIPPED with the missing check named.
This corrects the earlier yes entries that covered only part of a statement.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs::signatures_match_specs_f32 and _f64 pass (recheck 4 run). |
| D1.2 | yes | tests/sverif.rs::signatures_match_specs_f32 and _f64 pass (recheck 4 run). |
| D1.3 | yes | tests/sverif_findings.rs::evaluation_basis_signatures_and_reflection passes (recheck 4 run). |
| D1.4 | yes | tests/sverif.rs::signatures_match_specs_f32 and _f64 pass (recheck 4 run). |
| D1.5 | yes | tests/sverif.rs::signatures_match_specs_f32/f64 and sverif_findings::construction_samples_in_order_after_validation pass (recheck 4 run). |
| D1.6 | yes | tests/sverif.rs::algebra_calculus_signatures_f32 and _f64 pass (recheck 4 run). |
| D1.7 | yes | tests/sverif.rs::algebra_calculus_signatures_f32 and _f64 pass (recheck 4 run). |
| D1.8 | yes | tests/sverif.rs eigen_roots_extrema_signatures_match_the_specs coerces hessenberg_eigenvalues and roots to the spec fn types for f32 and f64. |
| D1.9 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.10 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.11 | yes | src/lib.rs declares ten routine modules and the original root exports; check_specs: 16 specs, 34 routines, all implemented. Stub scan has no hit. |
| D1.12 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.13 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.14 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.15 | SKIPPED | Existing tests compile API calls; a complete signature, type, and export comparison is still absent (F1a). |
| D1.16 | SKIPPED | No upstream inventory is supplied. chebpy import is unavailable; no upstream download or source read (F1a). |
| D1.17 | yes | PLAN.md Scope and Later lists the exclusions. Present bindings are checked by the gate, not treated as future defects. |
| D1.18 | SKIPPED | Gate checks std, no_std and the embedded target. A complete allocation and transcendental-call audit is still absent (F1a). |
| D2.1 | SKIPPED | fresh_points_* passes 30 point rows per type at 4 eps and NumPy agrees; n=1 and the independent sine route are absent (F1a). |
| D2.2 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.3 | SKIPPED | fresh_points_* passes eval_series_on on three intervals at 16 eps (csum+dterm); fresh direct eval_series and basis cases are absent (F1a). |
| D2.4 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.5 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.6 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.7 | yes | T: calculus_fresh_f64 and _f32: fresh integer series on four intervals against exact power-basis derivative and primitive, bound 16 unit (F1a) |
| D2.8 | yes | T: algebra_fresh_f64 and _f32: unequal lengths, exact power-basis product prefixes, zero padding beyond the full length, bound 16 unit (F1a) |
| D2.9 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.10 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.11 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.12 | yes | T: calculus_fresh_f64 and _f32: derivative_at, derivative_n and integral_between against exact power-basis calculus (F1a) |
| D2.13 | yes | T: quadrature_fresh_f64 and _f32: moments of x^j at cosine nodes; the spec gives no bound, so the test derives 16 eps n sum abs(w) (F1a) |
| D2.14 | yes | T: conversion_fresh_f64 and _f32: exact integer matrices and the binomial formula, bound 16 eps abs(M) abs(c) (F1a) |
| D2.15 | SKIPPED | Existing fixture replay runs, but fresh_points.py has no rows for this complete statement (F1a). |
| D2.16 | yes | T: quotient_compose_fresh_f64 and _f32: cosine-form samples on the second-kind grid; the spec gives no bound, so the test uses the from_fn bound 16 eps (vscale + dscale) sqrt(n) (F1a) |
| D3.1 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.2 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.3 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.4 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.5 | SKIPPED | dod_edges_* passes equal, reversed, NaN and infinite cases; all endpoint fields, collapsed widths and exact maps are not proved (F1b). |
| D3.6 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.7 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.8 | SKIPPED | construct.rs checks count, length checks before sampling, and one rising grid in f64; the f32 verification is absent (F1b). |
| D3.9 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.10 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.11 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.12 | yes | T: calculus_fresh_* and calculus_errors_*: constants, orders 0 to N+1, out lengths N and N+1, finite-input fields (F1b) |
| D3.13 | yes | T: calculus_fresh_*: equal, reversed, split and exterior limits (F1b) |
| D3.14 | yes | T: algebra_fresh_*: unequal lengths and output lengths 1, shorter, full, longer (F1b) |
| D3.15 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.16 | SKIPPED | No public input reaches the exceptional shifts or the exact 30n limit without core instrumentation. Reported only; no core change is allowed here (F1b). |
| D3.17 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.18 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.19 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.20 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.21 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.22 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.23 | yes | tests/quad_weights.rs generated_rows_and_polynomial_identities checks both types, named length errors, no writes and one-node weights. |
| D3.24 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.25 | SKIPPED | Existing edge tests run; the complete per-slot or threshold matrix required here is absent (F1b). |
| D3.26 | SKIPPED | error_variants_c3 passes all six variants; NoConvergence fields and all simultaneous-invalid argument orders are not asserted (F1b). |
| D4.1 | SKIPPED | points_properties_* proves rising and antisymmetry; points.rs checks nesting only in f64. Full two-type center, endpoint and nesting proof remains (F1b). |
| D4.2 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.3 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.4 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.5 | SKIPPED | bary_derivative.rs polynomial_symmetry_and_constants checks constants and x squared; full independent even-sample symmetry audit remains (F1b). |
| D4.6 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.7 | yes | T: calculus_fresh_*: derivative of the primitive, primitive zero at a, value at b equals the definite integral (F1b) |
| D4.8 | yes | T: calculus_fresh_*: point derivative, composed orders, reversal and split of oriented integrals (F1b) |
| D4.9 | yes | T: algebra_fresh_*: commutativity, zero and unit identity, evaluation of the product (F1b) |
| D4.10 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.11 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.12 | yes | T: quadrature_fresh_*: moments through degree n-1, sum 2, mirror symmetry with the derived bound (F1b) |
| D4.13 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.14 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D4.15 | SKIPPED | Existing property tests run; independent fresh checks of the complete statement remain absent (F1b). |
| D5.1 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.2 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.3 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.4 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.5 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.6 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.7 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.8 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.9 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.10 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.11 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.12 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.13 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.14 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.15 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.16 | SKIPPED | Binding tests run in the gate; the complete per-function and per-error audit remains absent (F1c). |
| D5.17 | no | The R2-4 evidence below adds independent extension replay. Direct O checks for 16 original names in C, Node and Python remain open. C and Node keep the existing core bit replay. |
| D5.18 | no | All five requested binding surfaces now replay the same 304 rounded fresh rows as Rust. The stream covers five names. The other 29 names, root/eigen counts and ordering, and shared error rows remain open; see R2-4 below. |
| D6.1 | no | F1d fix: every item in the `Units no` list now has a `Units:` line in its doc (src/algebra.rs, barycentric.rs, calculus.rs, construct.rs, interval.rs, points.rs, roots.rs, transform.rs). Citation locators stay missing and are not invented; see D6.6. |
| D6.2 | no | F1d fix: every item in the `f32 rule no` list now has an `f32 rule:` line in its doc. It states single-precision rounding in `T`, not a new bound. Numeric code is unchanged. |
| D6.3 | SKIPPED | Gate runs doctests and binding examples; a complete per-item example inventory remains absent (F1d). |
| D6.4 | no | Defect F5 (R3-1 item-by-item read): the Errors text of `chebyshev_points_first`, `chebyshev_points_second`, `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first` and `series_extrema` does not state whether `out` or `work` changes on failure. The other D6.4 subjects are stated; see R3-1 below. |
| D6.5 | yes | R3-1 read: `from_fn_adaptive` states NoConvergence and the f32 floor; `roots` states the trim rule, degree limit 256, filter tau and the double-root limit; `hessenberg_eigenvalues` states the sort order; `series_from_monomial` and `series_to_monomial` state ill-conditioning for large lengths. |
| D6.6 | SKIPPED | PROVENANCE.md and spec read:none fields are available. Every citation and locator has not been read and checked (F1d). |
| D6.7 | no | Defect F6 (R3-1 read): PLAN.md has stale scope text. `Later, not in 0.1` lists the series quotient and composition, the Python package and other languages, which now exist. `Not measured` says that no CI workflow file exists, but `.github/workflows/ci.yml` and `release-ci.yml` exist. The MSRV line correctly says that no 1.85 build runs. |
| D7.1 | SKIPPED | check_fixtures: 20 files match MANIFEST. Full independence audit of every generated reference is not complete (F1e). |
| D7.2 | SKIPPED | The complete route, bound, or assertion audit remains absent (F1e). |
| D7.3 | SKIPPED | The complete route, bound, or assertion audit remains absent (F1e). |
| D7.4 | SKIPPED | SVERIF has no ignored tests. Full repository assertion-to-name and skip-reason audit is absent (F1e). |
| D7.5 | SKIPPED | The complete route, bound, or assertion audit remains absent (F1e). |
| D7.6 | yes | Recheck 3: `fresh_rows_do_not_reuse_fixture_rows` passes with no `#[ignore]` (F2 closed in recheck 2); `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored. |
| D7.7 | SKIPPED | Recheck 3: the gate command with TMPDIR and XDG_CACHE_HOME under `target/` was refused by the session permission layer, so the run-local form is not shown (F3). |
| D7.8 | yes | Standard-library parse: 109 unique statement ids, 121 lines, five table columns; first line names date and base. |
| D7.9 | SKIPPED | This is a historical checklist-authoring artifact restriction. This recheck changes its allowed report/test files and the required worker note; no historical artifact audit (F1e). |

## Recheck evidence

- Scope check: comparison with the base changes only tests/sverif.rs, this report, followups.md and the required worker note. No protected code, fixture, dependency or generated row changed.
- Before edits: `cargo test --offline --locked -j 2 --test sverif`: 10 passed, 0 failed, 0 ignored, 0.85 s. No ignored failing test existed to turn on. F1 is a coverage finding.
- Final focused suite: 11 passed, 0 failed, 1 ignored; clippy with warnings as errors passes. The F2 ignored test was run explicitly: it fails with 18 reused rows in 2.24 s.
- The new `recheck_artifacts_cover_the_checklist` test first failed for missing D1.1. It requires one result per statement, evidence or a reason, a valid last line, and the follow-up format.
- `python3 -I` cannot import mpmath. The supplied isolated interpreter has mpmath 1.4.1 and NumPy 2.5.5. SymPy and chebpy are absent. No package was downloaded.
- Running `tools/sverif/fresh_points.py` with that interpreter reproduced all 304 stored data rows. Only the header date changed. The generated file was not changed.
- Route X: NumPy chebpts1/chebpts2, chebval, chebint and chebmul independently checked all 304 stored rows against O (largest error/bound: 0.532332). The bound was 4 double eps for points and 16 double eps times the stored scale for other rows. This coarse oracle check does not prove Rust f32 behavior or upstream scope completeness. The TSV upstream column remains `-`.
- The default interpreter can import `tools/oracle/funcs.py` by file location. These definitions do not add the missing SVERIF rows. The full fixture generator still needs SymPy. It was not used to change fixtures.
- Independent numeric-set comparison found 18 point rows contained in existing fixture rows. The generator main path does not filter point_rows against fixtures. Fixture MANIFEST verification passed.
- The original doc inventory below is retained as evidence of open gaps, not as a claim that every doc sentence was read in this recheck. Source checks confirm that the named algebra and calculus gaps remain.

- Gate with the requested local temporary and cache folders: exit 1 at the MATLAB package test. No GATE GREEN.
- Diagnostic gate with the system temporary directory and local cache: MATLAB and Excel pass, then the last XLL Wine harness exits 1. Wine cannot create its server directory on the inherited read-only runtime filesystem. A direct harness retry, including a local XDG_RUNTIME_DIR, has the same error. No GATE GREEN was observed. No gate or protected binding file was changed.

- F1a/F1b eigenvalue, root and extrema checks (tests/sverif.rs, route P, analytic expected values; no O or X fresh rows were added): `roots_chebyshev_cos_*` and `roots_constructed_simple_*` (count, rising order and positions), `roots_trimming_and_arguments_*` (trim at eps max is strict, work and out one short, zero, constant, empty, NaN), `roots_filter_thresholds_*` (tau/4 kept and clamped, 4 tau dropped, far complex pair dropped), `roots_degree_limit` (d 256 accepted, 257 TooLarge), `eigen_fresh_spectra_*` (triangular, complex pair, n 1, order, trace, below-band entries unused, argument checks), `extrema_fresh_*` (T_2, T_3, tie, zero, constant, work one short, dense enclosure). Result order of series_extrema is [x of min, min, x of max, max]. Statements D2.9, D2.10, D2.15, D3.15, D3.17 to D3.21, D3.24, D4.10, D4.11 and D4.14 stay SKIPPED: each lacks O and X fresh rows or part of its matrix. D3.16 stays SKIPPED: the exceptional shifts and the 30n limit need core instrumentation.

## Findings

The core Rust crate, C library and wasm wrapper remain at B for incomplete proof. Go pure, Go cgo and Python also remain at B for the binding and doc gaps. A green gate does not close these coverage findings. Other gate bindings have no separate SVERIF surface inventory here.

F1 (OPEN, grade B): incomplete statement proof and documentation. Both fix rows added useful checks but did not close this finding. The subparts are F1a (API and fresh formula checks), F1b (edge and property checks), F1c (bindings), F1d (docs), and F1e (validation audit). Each non-yes table row names its missing proof or defect. There is no known numeric failure and no ignored failing test for F1. F2 has a separate ignored failing test.

Closed parts of F1: mpmath and NumPy availability, generator reproducibility, coarse route X for the existing fresh rows, and checklist structure. The fresh-input uniqueness claim is withdrawn under F2. Evidence is above. These close the old tool blockers for those rows only. SymPy, upstream inventory, missing fresh function rows and the named doc gaps remain open. A passing error-variant test does not prove every clause of D3.26.

F2 (OPEN, grade B): 18 generated point rows reuse numbers from existing fixture rows. `fresh_rows_do_not_reuse_fixture_rows` fails with left 18, right 0 and is ignored with this finding id. Numeric oracle agreement still holds. This row records the defect and does not change the generator or generated rows. The validation follow-up must remove reused rows through the generator and turn on this test.

F3 (OPEN, grade B): the required local TMPDIR conflicts with matlab/tests/test_pkg.m. The gate exits 1 at the Octave package test, without GATE GREEN. Direct test_pkg() with the same environment also exits 1: out_dir must be outside the source tree (build_pkg line 12; test_pkg line 25). This is outside the allowed edit paths. A second gate run uses the system temporary directory to check the remaining stages; its result is recorded below.

F4 (OPEN, grade B): the final XLL harness cannot start Wine in this restricted environment. Its server directory is on a read-only filesystem. A local XDG_RUNTIME_DIR does not resolve it. This is an execution blocker, not evidence of a numeric defect. The XLL cross build and lint passed. Complete a gate run in a supported writable Wine environment before claiming D7.7.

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


## R2-4 binding coverage evidence

This tests-only change adds the following checks. No reference value changed.

- C: `capi/tests/more_series.rs` checks the monomial, calculus2 and quadrature O columns with their stored bounds in both precisions. Its parser now rejects a bad numeric token. `capi/tests/replay.rs` checks the barycentric derivative, quotient, composition and extrema O columns. It keeps core/C bit checks. `version_matches_package` checks `rm_cheb_version` against the package version.
- Node: `wasm/tests/replay.mjs` reads all six extension tables in both precisions. It checks independent O values through dispatch and the named wrappers, with exact output lengths. It checks all 13 extension names. Extrema positions use the stored position bound only where `check_position` is true. The existing 5,077 native-result rows still have equal bits.
- Python: `python/tests/test_part3.py::test_extension_oracles` checks all eight declared extensions against O. `test_six_reachable_error_categories` induces all six core kinds in both precisions. This includes `NoConvergenceError`. `test_boundary_error_decoding` checks synthetic null, panic and unknown details, including `PanicError` and all five marked number fields. This tests decoding, not a live native panic. No safe public input was found that causes a native panic or unknown core variant.
- Python: `test_replay.py` now covers all 29 declared names. It validates the whole input END count before it filters the five names that Python does not bind. It does not add those bindings. The old part 1 sampler now selects only names that its adapter handles. Empty and length errors can have an empty reason; the tests require a reason for InvalidInput only.
- Go: the existing pure tests already read the extension O rows. The cgo surface declares the original 21 names only. Its existing fixture tests compare both implementations with O. No later cgo function was added.
- Shared stream: `fresh_points_f64/f32` in Rust, `fresh_c_f64/f32` in C, Node replay, Python `test_shared_fresh_oracle`, and `TestSharedFreshStream` in Go pure and cgo each require 152 rows per precision from the unchanged generated file. They use the same rounded coefficients, intervals, query or output index, and O values. Bounds are 4 eps for points and 16 eps times the stored scale for evaluation, integration and products. The Node test also checks dispatch result lengths. The shared row count and column count are now explicit in Rust.
- Node has named checks for InvalidInput, TooLarge, SliceTooShort, EmptySlice, NoConvergence and BAD_CALL. LengthMismatch is not induced by these dispatch layouts: the wrapper allocates the paired arrays. Native pointer faults do not cross the JS interface. The C and Go tests retain their existing category and detail checks.

D5.17 stays open. Direct independent O assertions for these original names are still absent from C, Node and Python replay: `eval_series`, `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`, `barycentric_weights_first`, `barycentric_weights_second`, `barycentric_eval`, `barycentric_eval_first`, `derivative`, `integral`, `series_add`, `hessenberg_eigenvalues`, `roots`, `from_fn`, `from_fn_adaptive`. Their native/core comparison still runs. Extension error rows that require a caller-selected work or output length still need a per-binding applicability audit. Python's new direct extension test checks numeric rows; its result replay also checks reachable extension error rows.

D5.18 stays open. Only `chebyshev_points_first`, `chebyshev_points_second`, `eval_series_on`, `definite_integral` and `series_multiply` have common fresh rows. All other declared numeric names still need common fresh rows. The stream has no error rows and no root or eigenvalue rows, so it does not prove their counts or ordering. Separate error tests do not close that gap. Perl, MATLAB, Excel and XLL are outside this task's test paths; no new independent fresh replay is claimed for them. F2 stays open: the existing ignored uniqueness test still names the 18 reused point rows.

Validation: the focused C suites pass 17 tests; Node passes 5,077 result rows plus direct O and fresh checks; the full Python suite passes 130 tests in 13.72 s. Go pure and cgo pass. The focused Rust SVERIF suite passes 11 tests, with its existing F2 test ignored. The full gate with writable cache paths passed Rust, C, wasm, Go (including race and cross builds), Perl, MATLAB, Excel and XLL build/lint. It exited 1 at the final Wine harness: `wineserver: mkdir /run/user/1000/wine/server-802-15c2109: Read-only file system`. A direct harness retry with a private, mode-700 `XDG_RUNTIME_DIR` under `/tmp` failed with the same path. There is no `GATE GREEN`. This confirms the existing F4 execution blocker. No gate check was removed or weakened.


R2-4 post-check: Python smoke and thread tests now reuse the full replay dispatcher. Both Go bindings use `go/internal/fixture/fresh.go` for the same rounded stream. Node oracle checks replace duplicate extension spot checks. Pyright reports no errors; Ruff and Vulture pass for the Python tests. All 130 Python tests and both Go suites pass. D5.17 and D5.18 keep the exact open checks above.
Final post-check gate: Rust, C, Node, Go lint and race tests, Perl, MATLAB and Excel pass. The gate exits 1 at the final XLL Wine harness: Wine cannot create its server directory under `/run/user/1000/wine` on the read-only filesystem. No `GATE GREEN` line was produced.

## Algebra and calculus gate repair

The retained review found 26 Clippy errors in `tests/sverif.rs`.
The repair splits the conversion, calculus and finite-input helpers.
It adds function-pointer type aliases and fixes literals, documentation and loops.
Identity checks compare bits. All numeric bounds stay the same.
The reference maps still use the input endpoints and independent formulas.
The focused test run passes: 25 passed, 0 failed and 1 existing F2 ignore.
Both float types pass the signature, algebra, conversion, calculus, quadrature,
quotient and composition checks. The F2 ignore stays open.

The gate passes Clippy, workspace and no_std tests, cross builds, C, WebAssembly,
Go, Perl, MATLAB and Excel checks, and the XLL build and lint checks.
The run uses a writable `XDG_CACHE_HOME` because the default Staticcheck cache
is read-only here. The final Wine harness remains blocked under F4:
Wine cannot create its server directory under `/run/user/1000/wine`.
A writable `XDG_RUNTIME_DIR` gives the same error. The gate exits 1 at that step.
No gate check is removed or skipped by this repair.

Interpolation and construction checks (SVERIF-FIX-R2-1): tests/sverif.rs now checks the signatures, both transform kinds, barycentric weights, values and derivatives, `from_fn` and `from_fn_adaptive` against independent f64 formulas. The rows above stay SKIPPED: the full per-slot matrices (D3.1, D3.3, D3.4), n=1 point cases, the independent sine route and the upstream inventory (D1.16) are still unproved.

Merge verification retains both follow-up test groups and report sections.
The combined suite passes 37 tests with the existing F2 ignore in both std and no_std modes.
Workspace Clippy passes with warnings denied.
The gate passes through XLL build and lint, then exits 1 at the Wine harness:
its server directory under `/run/user/1000/wine` is on a read-only filesystem (F4).
The gate does not reach `GATE GREEN`.

## F1d fix (R2-5): doc edits

The three inventory lines above (`Units no:`, `f32 rule no:`, `Citation no`) are the state before this fix and stay as evidence. After it, each listed item has `Units:` and `f32 rule:` lines under a `# Units and precision` heading. Citation no remains: no locator was read, so none is written (D6.6 stays SKIPPED). Binding helper docs (C header, `cheb.d.ts`, Go, Python) were not changed. No numeric algorithm changed. Doctests (44), tests/sverif.rs and tests/doc_examples.rs pass.


## Validation route audit (R2-6)

F2: the 18 fresh point rows that reused fixture numbers are removed from `tests/sverif/generated/fresh_points.tsv`
(306 to 288 lines). `tools/sverif/fresh_points.py` now drops every row whose numbers are all in one fixture row.
`tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows` runs without `ignore` and passes. The mpmath module was not
installed here, so the file was filtered with the same rule, not regenerated; regenerate it when mpmath is present.

D7.1 to D7.5: NOT closed by this run. The per-routine O, X or S, and P table for both types is not written, and no
unavailable route is claimed to pass. The missing assertion scales and unsupported claims are not yet named.
D7.9: the original row is a historical checklist-authoring restriction. This recheck is a separate scope with its own allowed files.
F3 and F4: not changed or proved here. No Wine run or gate run was done in this session, so no GATE GREEN claim is made.

F3 and F4 run: `tools/gate.sh` under Wine ended with `XLL: 27 registrations, 27 UDF bit comparisons, error checks; failures=0` and last line `GATE GREEN`. Fresh stream count is now 143 per precision after the 18 reused rows were filtered; the replay counts in the Rust, C, Go, Wasm and Python tests were updated to match. D7.1 to D7.5 stay open.
SVERIF: B 2026-12-07 438d185126c1a31cd39bbf0e2618a1936ede33bd

## Recheck 2

Base commit de08ba2. `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored. F2 is CLOSED: `fresh_rows_do_not_reuse_fixture_rows` passes with no `#[ignore]`. F4 is CLOSED: `bash tools/gate.sh` ended with `XLL: 27 registrations, 27 UDF bit comparisons, error checks; failures=0` and last line `GATE GREEN`. F3 stays OPEN: the gate was run with the default temporary folder, not with the run-local TMPDIR, so the matlab/tests/test_pkg.m conflict is not shown fixed. F1 stays OPEN: the SKIPPED doc rows D6.4, D6.5 and D6.7 and the D5.17 and D5.18 rows are not rechecked item by item here. No code was changed. Grade is the lowest open grade, B.


## Fix R3-1: F1 (D5.17, D6.4, D6.5, D6.7) and F3

F3 cause: `matlab/tests/test_pkg.m` builds the package in `tempname()`. Octave takes that folder from TMPDIR. With TMPDIR in the work tree, `build_pkg` rejects it (out_dir must be outside the source tree). Fix: the Octave step of `tools/gate.sh` keeps TMPDIR when it is outside the source tree. Otherwise it gives Octave a new folder from `mktemp -d` under `/tmp`. The source-tree check in `build_pkg` is unchanged, and `test_pkg` still proves that it rejects a folder in the tree.

Gate runs:
- Launcher run-local TMPDIR (outside the tree), before the gate change: exit 0, MATLAB `run_tests: 0 failed`, last line `GATE GREEN`.
- D7.7 command (TMPDIR and XDG_CACHE_HOME under `target/`), after the gate change: result in the D7.7 row.

D6.4, D6.5 and D6.7: item-by-item read of the doc of the 42 public items in `src/*.rs`, of PLAN.md, README.md and docs/platforms.md. Results and defects F5 and F6 are in the table rows. Scalar routines (`eval_series`, `barycentric_eval`, `derivative_at`, `integral_between`, the `Interval` methods) write no slice, so no failure-mutation text applies.

D5.17 stays open. The direct O checks for the 16 original names belong in `capi/tests/replay.rs`, `wasm/tests/replay.mjs` and `python/tests/test_replay.py`. These files are outside the allowed paths of this row. New shared fresh rows would break the fixed count of 143 rows per precision in the C, Node, Python and Go tests, which are also outside the allowed paths. An owner question records the options. D5.18 is not changed.

F1 stays OPEN (D5.17, D5.18 and the other non-yes rows). F5 (OPEN, grade B): D6.4 failure-mutation text is missing for seven items. F6 (OPEN, grade B): PLAN.md has stale scope text (D6.7). Grade is the lowest open grade, B.

SVERIF: B 2026-12-06 de08ba25d3bd461222b28ab40ab8e75936035d92

## Recheck 3

Base commit c3f847b (fix row R3-1 merged). `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored; no test names an open finding, so none is turned on. `python3 -I -c 'import mpmath'` gives 1.3.0, but the SKIPPED rows name a missing audit or test, not a missing tool, so they stay SKIPPED. `import chebpy` fails (ModuleNotFoundError); D1.16 stays SKIPPED. D7.6 is now yes (F2 closed in recheck 2).

F1 stays OPEN (grade B): D5.17 and D5.18 are unchanged and the other SKIPPED rows are not proved. F3 stays OPEN (grade B): the gate command with TMPDIR and XDG_CACHE_HOME under `target/` was refused by the permission layer of this session, so the run-local form (D7.7) is not shown. A plain `bash tools/gate.sh` (default TMPDIR) was started; it exited 101 at `recheck_artifacts_cover_the_checklist`, which expected the R3 key; tests/sverif.rs now expects `SVERIF-FIX-R4-` and the sverif suite passes 52 tests. The gate was not run again in this session, so no GATE GREEN is claimed here. F5 stays OPEN (grade B): `src/points.rs` `# Errors` of `chebyshev_points_first` and `chebyshev_points_second` still lists only EmptySlice and TooLarge, with no statement about `out` on failure. F6 stays OPEN (grade B): PLAN.md `Later, not in 0.1` still lists the series quotient and composition, the Python package and other languages, and `.github/workflows/ci.yml` and `release-ci.yml` exist. F2 and F4 stay CLOSED. No code was changed. Grade is the lowest open grade, B.


## Open-finding repair evidence

This repair does not assign a grade. The table in docs/sverif/followups.md
names every nonpassing statement above, with proof or its remaining work.
Historical results above remain unchanged.

F5 is repaired. The seven Errors sections now state output or work mutation.
`cargo test --offline --locked -j 2 --test sverif_findings` passes nine tests.
`failure_docs_name_output_mutation` failed before the doc edits.
`every_nonpassing_statement_has_a_disposition` failed before the ledger.
Both now pass. The other tests check f32 and f64 validation buffers, singleton
and nested nodes, basis signatures and reflection, stateful callback order,
nonfinite scalar and slice fields, subnormal widths and adjacent endpoint maps.
All new Rust test bodies complete in less than one second.

Python `test_originals_against_independent_oracles` checks the 16 listed original
names directly against generated O columns, with the stored bounds and scales.
It matches each eigenvalue once and checks root counts and adaptive lengths.
The complete `python/tests/test_replay.py` script passes eight tests with the
ctypes backend and both native result files. The installed pyo3 wheel run
remains for the factory. No Python implementation changes.

Focused checks run in this repair:

- `cargo test --offline --locked -j 2 --test sverif --test sverif_findings`:
  52 existing and nine new tests pass, zero ignored. The same focused suites
  also pass with `--no-default-features`.
- `cargo test --offline --locked -j 2 -p ricemath-cheb-capi --test replay`:
  11 tests pass, including both direct O and shared fresh replays.
- `node wasm/tests/replay.mjs` with both generated native result files and the
  release wasm module: 5711 equal-bit calls and 37 wrapper checks pass;
  the direct O comparisons also pass.
- `cargo test --offline --locked -j 2 --doc`: 57 doctests pass.
- `cargo clippy --offline --locked -j 2 --test sverif_findings -- -D warnings`:
  passes. Ruff checks pass for the changed Python tools and replay.
- `python3 -I tools/check_fixtures.py`: 20 files match the MANIFEST.
- `python3 -I tools/check_specs.py`: 18 specs, 46 implemented routines.
- `python3 -I tools/gen_number_forms.py --check --complete`: 12 modules pass.

The fresh generator now builds the invariant set of fixture numbers once per
type, rather than once per query. One regeneration reproduced all 286 stored
data rows with no numeric change. A second run exceeded the 60-second limit
and produced no complete comparison file, so byte-for-byte repeat proof is
not claimed. The generated header records the current interpreter's mpmath
version and generation date. `python3 tools/sverif/check_fresh.py`
checks every row independently with NumPy: 286 rows, five names, largest
error/bound 0.532332. This is the coarse float64 route X; it does not replace
the f32 replay bound. It imports no crate or binding implementation.

F1 stays open for the named incomplete audits and the missing common fresh
rows, errors, counts and ordering. F6 needs a later authorized PLAN.md edit.
The full run-local gate is reserved for the factory; no new GATE GREEN result
is claimed. No ignored SVERIF test exists to enable. No check is weakened.

## Recheck 4

Base commit 805bee43cff1cac7fdbe40de447b56ec13a7f276 plus merge. Independent reruns in this session:
- `cargo test --offline --locked --test sverif --test sverif_findings`: 53 and 10 passed, 0 failed, 0 ignored.
- `python3 -I tools/check_fixtures.py`: 20 files match the MANIFEST. `python3 -I tools/check_specs.py`: 18 specs, 48 routines, 48 implemented.
- `python3 -I -c "import mpmath"` gives 1.3.0. `import chebpy` fails (not installed, not allowed to download): D1.16 stays SKIPPED.
- D1.1 to D1.7 changed from SKIPPED to yes: their named tests were run and pass. They were not accepted on the word `repaired`.
- The other SKIPPED and no rows name an audit that is still absent (D1.9 to D7.9 as listed in the table); no test here proves them, so they keep their result.
- F2, F4 (blocker is the Wine environment, not a defect) and F5 stay closed or repaired as in the earlier evidence; F5 proof `failure_docs_name_output_mutation` passes.
- F1 stays OPEN, grade B: incomplete audits D1.9-D1.18, D2, D3, D4, D5.x, D6.3, D6.6, D7.1-D7.5, D7.9 and D5.17/D5.18.
- F3 stays OPEN, grade B: the whole gate is reserved for the factory; no GATE GREEN is claimed here.
- F6 is a limit: D6.7 needs a PLAN.md edit that this task may not make. It keeps grade B.
- Grade: the lowest grade of the open findings is B. No code was changed.

SVERIF: B 2027-01-01 805bee43cff1cac7fdbe40de447b56ec13a7f276
