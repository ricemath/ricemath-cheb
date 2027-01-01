# Repair dispositions

This section supersedes the proposed work rows below. It does not assign a grade.
`repaired` names a focused proof. `open` names unfinished repository work.
`cannot close here` names an absent external input, a scope limit or a run restriction.
The report remains a historical independent check. Its results are not rewritten as passes.

| Finding | Disposition | Proof or limit |
|---|---|---|
| F1 | open | The statement table below names every nonpassing report row and its remaining work. |
| F2 | repaired | tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows passes with no ignore on the base and this repair. No fixture number was edited. |
| F3 | cannot close here | D7.7: the full gate is reserved for the factory in this session. |
| F4 | repaired on the base | The report records the later successful XLL harness. This repair does not claim a new Wine or full-gate run. |
| F5 | repaired | failure_docs_name_output_mutation failed before seven error-doc edits and passes after them; validation_failure_preserves_buffers checks both precisions. |
| F6 | cannot close here | D6.7: PLAN.md is outside this packet scope; no plan edit is made. |

| Statement | Disposition | Proof or remaining work |
|---|---|---|
| D1.1 | repaired | tests/sverif.rs::signatures_match_specs_f32 and signatures_match_specs_f64 coerce both point functions. |
| D1.2 | repaired | tests/sverif.rs::signatures_match_specs_f32 and signatures_match_specs_f64 coerce all four direct transforms. |
| D1.3 | repaired | tests/sverif_findings.rs::evaluation_basis_signatures_and_reflection adds both evaluator fn types for f32 and f64; root exports resolve to the module items. |
| D1.4 | repaired | tests/sverif.rs::signatures_match_specs_f32 and signatures_match_specs_f64 coerce the four barycentric signatures. |
| D1.5 | repaired | tests/sverif.rs::signatures_match_specs_f32/f64 coerce both constructors. tests/sverif_findings.rs::construction_samples_in_order_after_validation passes a stateful FnMut in both types. |
| D1.6 | repaired | tests/sverif.rs::algebra_calculus_signatures_f32 and algebra_calculus_signatures_f64 coerce the three calculus signatures. |
| D1.7 | repaired | tests/sverif.rs::algebra_calculus_signatures_f32 and algebra_calculus_signatures_f64 coerce both algebra signatures. |
| D1.9 | repaired | tests/sverif_retained.rs::float_contract_f32/f64 checks every C1 constant and operation, conversions, libm results, and all Interval methods. float_sealing_has_only_the_two_supported_implementations audits the private sealing bound and both implementations. |
| D1.10 | repaired | tests/sverif_formulas.rs::error_traits_variants_and_constants checks every C3 field, Display text, core::error::Error, the non-exhaustive declaration, MAX_LEN, MAX_ORDER and VERSION. |
| D1.12 | repaired | tests/sverif.rs::signatures_match_specs_f32 and signatures_match_specs_f64 coerce both barycentric derivatives. |
| D1.13 | repaired | tests/sverif.rs::algebra_calculus_signatures_f32 and algebra_calculus_signatures_f64 coerce all five signatures. |
| D1.14 | repaired | tests/sverif.rs::algebra_calculus_signatures_f32/f64 cover conversions; eigen_roots_extrema_signatures_match_the_specs covers extrema for both types. |
| D1.15 | repaired | tests/sverif.rs::algebra_calculus_signatures_f32/f64 coerce quotient and composition; docs/sverif/followups.md records them as present extensions of release 0.1. |
| D1.16 | cannot close here | No upstream inventory or source copy is supplied offline. This repository cannot establish upstream completeness from its own function list. Do not fetch or infer upstream APIs. |
| D1.18 | open | Host tests cover std and no_std. A full allocation and transcendental-call audit of all current modules is still required; host builds alone do not prove it. |
| D2.1 | repaired | fresh_formula_oracles_both_precisions adds singleton and full-grid rows at lengths 1, 2, 6 and 11. formula_points.py uses 60-digit sine definitions and a separate NumPy cosine calculation; Rust uses 4 eps. |
| D2.2 | repaired | fresh_formula_oracles_both_precisions checks all four direct transforms with constant, basis and mixed rounded data. The generator checks 60-digit cosine inner products and independent NumPy fitting/evaluation. Bounds remain C6. |
| D2.3 | repaired | fresh_formula_oracles_both_precisions adds direct eval_series on rounded constant, basis and mixed inputs at the C7 type-specific bound. Existing fresh_points_f32/f64 checks physical intervals; evaluation_basis_signatures_and_reflection checks basis vectors. |
| D2.4 | repaired | fresh_formula_oracles_both_precisions checks both weight formulas against product-derived weights and both values against independent Lagrange products. NumPy power fitting supplies a second calculation. k=32 and the Lagrange scale are fixed before running Rust. |
| D2.5 | repaired | fresh_formula_oracles_both_precisions now checks cubic and exponential callbacks on three intervals at four lengths. O uses 60-digit sampled cosine sums; NumPy fitting checks the exponential coefficients. The original C6 bound is retained. |
| D2.6 | repaired | tests/sverif_thresholds.rs::adaptive_sequence_floor_and_strict_threshold_both_types checks complete sampled grids through 257 with prescribed constant or top-mode data. Analytic coefficients independently determine resolution, stop counts, tolerance floor and strict retention; the supplemental 60-digit cubic oracle remains in fresh_formula_oracles_both_precisions. |
| D2.9 | repaired | tests/sverif_spectral.rs::fresh_spectral_oracles_both_precisions checks ten matrices per type: real, complex-pair, nonnormal, split and triangular. O is mpmath.eig at 60 digits; X is NumPy. Every expected eigenvalue matches one unused result at 16*n*eps*norm_F*cond. |
| D2.10 | repaired | fresh_spectral_oracles_both_precisions checks 15 root rows per type on three intervals. O uses 60-digit power roots or T_n cosine roots; exact rational factors and NumPy check them. Counts are exact; the original conditioned root bound uses its minimum k=64. root_thresholds_and_trimmed_lengths_both_types checks trimming. |
| D2.11 | repaired | fresh_formula_oracles_both_precisions now includes every node of lengths 1, 2, 6 and 11, both kinds and types, as well as separated off-node queries. Expected derivatives come from Lagrange products and NumPy power derivatives. The original 32 eps derivative scale remains unchanged. |
| D2.15 | repaired | tests/sverif_spectral.rs::fresh_extrema_oracles_both_precisions checks 33 analytic candidate sets per type on three intervals. O evaluates exact dyadic powers at 60 digits; NumPy independently checks stationary roots. The generator states the missing spec tolerance and result order, and propagates C7 and conditioned root bounds. Constants and exact ties select the smallest coordinate. |
| D3.1 | open | Point maximums and rejection above MAX_LEN are now checked. The complete length matrix for the other public routines remains to be added. |
| D3.2 | open | nonfinite_scalar_and_slice_slots checks 15 scalar/slice positions with NaN and both infinities in both types. Extension routines and callback result matrices remain to be audited. |
| D3.3 | open | Subnormal interval widths are checked. Signed zeros, negative, subnormal and largest finite values for every other scalar/slice slot remain to be audited. |
| D3.4 | open | Both type-specific minimum-subnormal widths are checked. A complete paired overflow, underflow and width-loss matrix remains to be added. |
| D3.5 | repaired | tests/sverif_findings.rs::interval_endpoint_fields_and_subnormal_width and adjacent_interval_endpoints_map_exactly check both fields, all three nonfinite values, invalid order, collapsed and accepted subnormal widths, adjacent endpoints and exact endpoint maps in both types. |
| D3.6 | repaired | retained_edges_and_barycentric_properties_both_precisions checks both evaluators at exterior points, exact endpoints, adjacent interior points, center, constants and linear series in both formats. C7 is not extended outside the interval. |
| D3.7 | repaired | retained_edges_and_barycentric_properties_both_precisions checks every actual node of lengths 1, 2, 6 and 11 for both kinds and formats. Values reproduce samples bitwise; derivatives reproduce the quadratic, constant and singleton rules. |
| D3.8 | repaired | tests/sverif_findings.rs::construction_samples_in_order_after_validation checks exact count and mapped rising nodes for lengths 1, 2, 7 and 19, and zero callback calls on short work in both types. |
| D3.9 | repaired | retained_edges_and_barycentric_properties_both_precisions checks all invalid tolerance classes, capacities 0 and 32, and exact/short work for grid and nongrid capacities. Named error fields, zero callback calls and unchanged sentinel buffers are asserted. |
| D3.10 | repaired | tests/sverif_thresholds.rs::adaptive_sequence_floor_and_strict_threshold_both_types checks resolved/unresolved sequences at 17, 33, 65, 129 and 257, resets after a failed grid, exact equality and adjacent tolerances, and floor-dominated tails in both types. |
| D3.11 | repaired | retained_edges_and_barycentric_properties_both_precisions checks capacities 33, 48, 65 and 80: success clears the whole tail; abs fails with the exact NoConvergence reason, retains largest-grid coefficients and preserves the unused sentinel tail. The latter comparison uses fixed construction only as a mutation check, not an oracle route. |
| D3.15 | repaired | tests/sverif.rs::eigen_fresh_spectra_f32/f64 covers n=1, real and complex n=2, split blocks and lengths. qr_order_limit_and_deflation_boundary_both_types adds MAX_ORDER and values below, at and above the C11 deflation boundary. The spectral stream supplies independent split-block values. |
| D3.16 | repaired | eigen::tests::driver_observes_exceptional_steps_and_exact_total_budget observes the actual QR driver in both types: 120 consecutive steps for n=4, including 10 and 20, then NoConvergence before step 121. exceptional_shifts_use_both_subdiagonals checks shift values at 10 and 20 and ordinary shifts on adjacent steps. qr_budget_allows_deflation_after_the_last_step checks deflation at the budget boundary. |
| D3.17 | repaired | tests/sverif_thresholds.rs::all_matrix_entries_must_be_finite_both_types rejects NaN and both infinities in every 4x4 slot before writes, then checks finite below-band storage is cleared and unused. It failed at slot 8 before the repair. Rust and pure Go now enforce the unchanged spec finite-entry rule. |
| D3.18 | repaired | tests/sverif_retained.rs::root_thresholds_and_trimmed_lengths_both_types checks below, equal and above eps*max, exact degree-one values, positive and negative constants, signed-zero series, and named length errors. |
| D3.19 | repaired | root_degree_and_workspace_limits_both_types accepts degree 256 in both types and rejects 257 before output/work checks. It tests exact and one-short work/output. root_thresholds_and_trimmed_lengths_both_types checks a MAX_LEN vector that trims to degree one. |
| D3.20 | repaired | tests/sverif_thresholds.rs::root_filter_below_equal_above_tau_both_types uses exact linear roots at both interval extensions and dyadic quadratic near-real pairs at half, equal and twice tau. Counts, inclusive equality, clamping and mapping to [2,6] are asserted for both types. |
| D3.21 | repaired | fresh_spectral_oracles_both_precisions checks exact-factor close roots 1/512 apart, an exterior root, a complex pair, far-offset intervals and T_7/T_13. Counts and positions satisfy the original conditioned bound in both formats. Double roots retain no count promise. |
| D3.22 | repaired | retained_edges_and_barycentric_properties_both_precisions checks exact and one-short output/work lengths. conversion_input_order_and_sentinels_both_types adds empty and oversized inputs with invalid output/work, exact named fields and unchanged sentinels. |
| D3.24 | repaired | extrema_dense_power_values_and_ties_both_types checks zero, constants, interior extrema, equal endpoint maxima and one-short work. extrema_trimmed_degree_and_work_limits_both_types adds exact work and degrees 256 and 257 after trimming. |
| D3.25 | repaired | quotient_node_zero_and_composition_sides_both_types adds a nonconstant denominator zero only at a grid node and its nonzero perturbation. Both sides of each composition endpoint are checked. retained_edges_and_barycentric_properties_both_precisions covers minimum subnormals and exact/short 2n work. |
| D3.26 | open | Existing edge tests pass, but the complete per-slot and threshold matrix specified in docs/sverif/dod.md for this row remains unwritten. Keep this row open until each named case has a direct assertion. |
| D4.1 | repaired | tests/sverif_findings.rs::points_have_exact_limits_and_nested_nodes checks singleton zero, odd centers through MAX_LEN, exact endpoints and nested nodes in both types; tests/sverif.rs::points_properties_f32/f64 checks bitwise antisymmetry. |
| D4.2 | repaired | tests/sverif_retained.rs::transform_roundtrips_propagate_both_bounds checks dyadic data and constants for both kinds and types. It adds the C6 return-transform bound to n times the coefficient bound, using |T_k| <= 1. Independent formulas are checked separately in the O/X stream. |
| D4.3 | repaired | tests/sverif_findings.rs::evaluation_basis_signatures_and_reflection checks cosine values at rounded inputs, parity and exact endpoints for degrees 0, 1, 2, 7, 13 and 29, using C7 bounds for each type. |
| D4.4 | repaired | fresh_formula_oracles_both_precisions supplies O and X/S constant, basis and mixed interpolation. retained_edges_and_barycentric_properties_both_precisions checks alternating weight signs, exact node values and off-node constants; the quadratic derivative check covers sampled polynomial symmetry in both kinds and formats. |
| D4.5 | repaired | retained_edges_and_barycentric_properties_both_precisions checks constant derivative zero at nodes and off nodes, singleton zero, and odd derivatives of even quadratic samples for both kinds and formats. The new test failed before the scaled-quotient repair. |
| D4.6 | repaired | construction_polynomial_tail_and_first_stop_both_types checks cubic tails against independently expanded power coefficients and the C6 bound on three intervals. Adaptive calls total 17+33, return length four and clear the tail. The supplemental O stream checks the same C8 stopping rule independently. |
| D4.10 | repaired | fresh_spectral_oracles_both_precisions checks order, conjugate pairs, trace and determinant for ten matrices per type. Trace bounds sum eigenvalue bounds; determinant bounds propagate products and include f64 accumulation error. O and X spectra are independently computed. |
| D4.11 | repaired | fresh_spectral_oracles_both_precisions checks rising roots, independent T_n cosine positions, and residuals evaluated by an independent trigonometric sum. The residual bound propagates root position through sum j^2|c_j| and adds the C7 evaluation term. |
| D4.13 | repaired | tests/sverif_thresholds.rs::monomial_roundtrip_and_multiply_x_both_types uses exact degree-four power and inverse matrices on three fresh vectors. It checks the forward formula before the round trip, propagates both 16 eps matrix bounds, and compares multiply-x and full multiplication separately against exact coefficients. |
| D4.14 | repaired | extrema_dense_power_values_and_ties_both_types checks independent power values at 129 points, analytic quadratic stationary and endpoint values, constants and the smallest-coordinate tie rule on two intervals. C7 supplies the value bound; the stationary root and maps are dyadic. |
| D4.15 | repaired | sampled_identities_with_independent_coefficients_both_types checks quotient by one, identity composition and constant composition at three fitting output lengths. Exact power/Chebyshev identities give the expected coefficients. The test derives its bound from C6 with |p| <= sum|c| and |p′| <= sum k^2|c_k|. |
| D5.1 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.2 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.3 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.4 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.5 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.6 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.7 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.8 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.9 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.10 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.11 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.12 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.13 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.14 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.15 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.16 | open | The binding replay runs, but the complete per-function, per-error and field audit specified in docs/sverif/dod.md for this binding row remains unwritten. A replay pass alone does not close every clause. |
| D5.17 | open | Python now directly checks all 16 listed original names against stored O values in test_originals_against_independent_oracles. C replay passes 11 tests; Node replay passes 5711 calls and its O checks. A complete per-binding applicable-fixture inventory, including C construction oracle checks and Go, remains to be reconciled before the whole statement can close. |
| D5.18 | open | The numerically unchanged shared stream has 143 rows per type and five names. The other 29 original-audit names, shared errors, and root/eigen count and ordering records still need generation and replay in every applicable binding. This is unfinished repository work, not an external-source limit. |
| D6.1 | open | The older named unit/citation gaps were edited on the base. A complete inventory of all current types, constants and binding helper docs is still absent; the earlier partial text scan is not full proof. |
| D6.2 | open | The older named f32 doc gaps were edited on the base. The full current public-function f32-rule inventory is still absent. |
| D6.3 | open | Rust doctests and the Python/Node replay run here. A checked-use-example inventory for every public item and binding helper remains to be written. |
| D6.4 | repaired | F5 repaired: tests/sverif_findings.rs::failure_docs_name_output_mutation failed before the doc edits and now passes for all seven items. validation_failure_preserves_buffers checks validation failures in both types. Existing usage text supplies nodes, convention, scale, sizes and domains. |
| D6.6 | open | Unread sources retain read:none and missing locators. This offline run cannot validate an unread locator against absent source text; the full citation-field audit also remains to be written. |
| D6.7 | cannot close here | F6 cannot close here: PLAN.md is outside this packet scope and the owner forbids task-plan edits. Its Later and Not measured lists are stale. Current scope corrections appear immediately below this table; a later authorized PLAN.md edit is required. |
| D7.1 | open | python3 -I tools/check_fixtures.py checks the MANIFEST. The full independence audit of every generator remains unwritten. No fixture or oracle definition is changed here. |
| D7.2 | open | A complete per-routine, per-type O/X-or-S/P matrix remains unwritten. Do not substitute an implementation bit comparison for an independent route. |
| D7.3 | open | New basis tests use the C7 type-specific bound; Python uses stored bounds and scales. The repository-wide assertion/scale audit remains unfinished. |
| D7.4 | open | The SVERIF suite has zero ignored tests. A repository-wide assertion-to-name and explicit skip-reason audit remains unfinished; there is no SVERIF ignore to remove. |
| D7.5 | open | New Python expected values come from independent fixture columns and eigenvalues are matched once each. Full dependency and plausible-broken-formula checks for every property remain unfinished. |
| D7.7 | cannot close here | F3 cannot close here: this session explicitly forbids the full gate. The factory must run TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh after creating both folders. This run has no GATE GREEN result. |
| D7.9 | cannot close here | This statement constrains the historical checklist-authoring task, not this repair task. The current scope expressly allows tests, docs and the required worker note. It cannot be retroactively proved by changing this repair. |

Current scope correction for F6: quotient and composition exist in src/construct.rs.
Python and the language folders in the repository exist. FFT transforms and Remez exist.
Workflow files include .github/workflows/ci.yml, release-ci.yml, release.yml,
c-release.yml, wheels.yml, npm.yml, cpan.yml, maven.yml and nuget.yml.
The old seed claim that there is no workflow file is historical.
A workflow file does not prove that a platform or MSRV build passed.

Continuation requirements: finish the open rows above with their original bounds.
Extend the generator and every applicable replay together for D5.18; include
root/eigen counts, sort order and shared error categories. Write the per-slot
edge matrices and the per-routine route/bound inventory. Keep the original
criteria and do not change a check to obtain a passing result.

## Supplemental formula repair

`tools/sverif/formula_points.py` makes `tests/sverif/generated/formula_points.tsv`.
It does not call the crate. It computes O at 60 digits and checks a second route
with NumPy. The expanded table has 571 rows per precision and 15 routine names.
The generator docstring gives each bound and scale. No bound comes from Rust errors.
Singleton and basis rows supplement coverage; they are not unique-input evidence.
The original shared binding stream stays unchanged. Supplemental rows do not close D5.18.

The new regression first failed in two places: a constant off-node derivative was
nonzero, and a mixed f32 derivative exceeded its 32 eps Lagrange derivative bound.
The derivative now subtracts the nearest sample and differentiates a scaled
quotient. This removes the nearest pole and avoids subtracting the rounded
interpolated value from the samples. Constant derivatives now give exact zero.
The new tests pass without changing the oracle or its bounds.
The existing plain API bit check detected two expected result changes.
`WRITE_PINS=1 cargo test --offline --locked -j 2 --test plain_api` regenerates
its compatibility snapshot from calls. This snapshot is not an oracle route.
The independent O checks establish the numeric repair.

Focused command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif_formulas
--test bary_derivative --test sverif_findings --test sverif`.
This runs 67 tests. The new tests each finish in less than one second.
`cargo clippy --offline --locked -j 2 --test sverif_formulas -- -D warnings` passes.
`python3 -I tools/check_fixtures.py` and `python3 -I tools/check_specs.py` pass.
Regeneration followed by `cmp` reproduces the supplemental table exactly.
Ruff checks the generator with the existing configuration and no new exception.
The full gate remains a factory check; this session does not claim GATE GREEN.

F1 stays open. The open rows above are work that remains in this repository.
They are not external limits and are not marked repaired. The existing continuation
requirements still apply. In particular, complete the full binding audit and shared
stream, the remaining edge/threshold matrices, the API and implementation audit,
and the per-routine documentation and validation-route inventories.


## Formula generator post-check repair

The reported Pyright and Refurb findings are `repaired`.
The original generator produced 20 Pyright errors and four Refurb findings.
`pyright tools/sverif/formula_points.py` now reports zero errors.
`refurb tools/sverif/formula_points.py` exits zero with no finding.
`ruff check --config tools/lint/ruff.toml tools/sverif/formula_points.py`
and `ruff format --check tools/sverif/formula_points.py` pass.

`Row` gives the output fields explicit types. The oracle number aliases name
mpmath's real base type and integer or float values. These type-only imports
do not convert reference values to float.
The string writer checks the result type of `mp.nstr` before it returns it.
`transform_rows` and `query_rows` remove nested calculation stages from `generate`.
No lint exception or limit was added. The four Refurb changes use `copy` and tuples.
The Complexipy check is still a factory check: the tool is not installed here,
and its package is not in the offline cache. No complexity result is claimed.

Regeneration and `cmp` reproduce `tests/sverif/generated/formula_points.tsv`
byte for byte. The existing independent calculations and bounds do not change.
The focused Cargo run of `sverif_formulas`, `bary_derivative`,
`sverif_findings` and `sverif` passes all 67 tests with no ignored test.
The `mw-test` wrapper selected zero Rust tests and returned a failure, so this
proof uses the direct Cargo command already given above.

This repair does not close the remaining open F1 rows. Their continuation
requirements above still apply. The full gate remains reserved for the factory.


## Retained edge and spectral proofs

The new tests in tests/sverif_retained.rs check both float types. They add
exact field assertions at root degree and work limits, conversion input order,
a denominator zero at one node, polynomial tails, and independent extrema.
Float constants and operations are compared with the native constants and libm.
No ignored Rust test was found in src/ or tests/.

`tools/sverif/spectral_points.py` generates the new spectral stream.
It uses mpmath at 60 digits for O, NumPy for X, and exact Fraction factors and
trace/determinant identities for S. The stream has 25 rows per precision.
Its bounds use the existing oracle rules and their minimum k. Rust output
never sets a bound or an expected value. The original shared binding stream
is unchanged; the new Rust stream alone does not close the binding audit.

The formula row-count regression failed with the old 259-row stream, before
the added exponential and node rows. The spectral count regression failed
with an empty stream before generation. Both now pass with generated data.
No numeric library result changed in this continuation. No grade is assigned.

The remaining open rows require more work in this repository. In particular,
the binding matrix, shared binding stream, complete input-slot matrices,
adaptive threshold sequence, and full documentation and route audits remain.
They are not external-input limits. F1 stays open until those proofs exist.
The full gate remains a factory check under the run restriction.

## Historical proposed work rows

KEY_TAIL: SVERIF-FIX-R4-1-DOCS-F5-F6
TITLE: Cheb SVERIF close F5 and F6 doc defects
SIZE: m
DEPENDS_ON: none
TEXT: F5 (D6.4) and F6 (D6.7). No ignored test exists to turn on. State in the Errors text of `chebyshev_points_first`, `chebyshev_points_second`, `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first` and `series_extrema` whether `out` or `work` changes on failure, as the code does. Update the stale scope text of PLAN.md (`Later, not in 0.1` and `Not measured`). Change doc comments only, no numeric code.
Files it may change: src/points.rs, src/transform.rs, src/roots.rs, PLAN.md, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the seven items of F5, when their `# Errors` doc is read, then each states whether `out` or `work` changes on failure.
2. Given PLAN.md, when `Later, not in 0.1` and `Not measured` are read, then no listed item exists in the repository and the CI workflow files are named.
3. Given the head, when `cargo test --offline --doc` runs, then all doctests pass.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-DIRECT-O-D5-17
TITLE: Cheb SVERIF direct oracle checks for 16 names in C, Node and Python
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D5.17). No ignored test exists to turn on. Add a direct assertion against oracle values from the generated fixtures for `eval_series`, `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`, `barycentric_weights_first`, `barycentric_weights_second`, `barycentric_eval`, `barycentric_eval_first`, `derivative`, `integral`, `series_add`, `hessenberg_eigenvalues`, `roots`, `from_fn`, `from_fn_adaptive` in each of the three replays. Limits: tests only.
Files it may change: capi/tests/replay.rs, wasm/tests/replay.mjs, python/tests/test_replay.py, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 16 names, when the C replay runs, then each name has a direct oracle assertion that passes.
2. Given the 16 names, when the Node replay runs, then each name has a direct oracle assertion that passes.
3. Given the 16 names, when the Python replay runs, then each name has a direct oracle assertion that passes.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-FRESH-STREAM-D5-18
TITLE: Cheb SVERIF shared fresh rows for all numeric names
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D5.18, D7.6). No ignored test exists to turn on. Extend tools/sverif/fresh_points.py with fresh rows for the other declared numeric names, error rows and root and eigenvalue rows with count and order, and update the fixed row count in every replay together. Limits: tests only.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, capi/tests/replay.rs, wasm/tests/replay.mjs, python/tests/test_replay.py, go/internal/fixture/fresh.go, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs with mpmath, then it writes the TSV again byte for byte and no row reuses fixture numbers.
2. Given the TSV, when it is read, then every declared numeric name has at least one row, and root and eigenvalue rows give count and order.
3. Given the Rust, C, Node, Python and Go replays, when they run, then each checks the same row count and passes.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-RUN-LOCAL-GATE-F3
TITLE: Cheb SVERIF show the run-local TMPDIR gate result
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D7.7). No ignored test exists to turn on. Run the gate with TMPDIR and XDG_CACHE_HOME under `target/` and record the result in the D7.7 row. Limits: tests only.
Files it may change: docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given TMPDIR and XDG_CACHE_HOME under `target/`, when tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN.
2. Given docs/sverif/report.md, when the D7.7 row is read, then it gives the command and its last output line.

KEY_TAIL: SVERIF-FIX-R4-5-API-EDGE-AUDIT-F1
TITLE: Cheb SVERIF API, edge and property audit in Rust
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D1, D2, D3, D4 SKIPPED rows). No ignored test exists to turn on. Add to tests/sverif.rs the signature coercions for both float types, n=1 point cases, the per-slot edge matrices and the two-type property checks named in the SKIPPED rows. Limits: tests only.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public routine, when tests/sverif.rs compiles, then it is coerced to its spec fn type for f32 and f64.
2. Given the D3 rows, when `cargo test --offline --test sverif` runs, then each slot of each matrix has a passing assertion.
3. Given the D4 rows, when the tests run, then each property is checked for f32 and f64 and passes.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

## Threshold and finite-entry continuation

D2.6, D3.10, D3.16, D3.17, D3.20 and D4.13 are repaired by the focused
proofs named in the table. No grade is assigned. The report stays historical.

D3.17 changed observable behavior. A nonfinite entry below the first
subdiagonal now returns InvalidInput with field h before any buffer changes.
Finite entries in that region still have no effect on the spectrum. The
unchanged spec requires every entry to be finite. Rust and pure Go now agree.
The former tests that accepted ignored NaN storage now assert the spec error.
The new all-slot test failed before the core repair and passes after it.

The adaptive proof uses permitted stateful callbacks to prescribe samples.
Each grid is constant or samples of 1 + T_(n-1). Their exact coefficients
are independent of the transform code. This gives exact resolution and
retention thresholds, not thresholds chosen from measured library errors.
The root-filter proof uses linear roots and x^2 + b^2. These formulas give
the real and imaginary parts independently of the colleague solver.

The QR observer calls the same driver as the public routine. It records
steps without changing the matrix or iteration choices. The production
observer is empty. The tests check both formats and the exact 30*n budget.
The shift-value tests check the actual shift selector at 10 and 20.

F1 remains open. The next continuation must complete D1.18, D2.15,
D3.1-D3.4, D3.26, D5.1-D5.18, D6.1-D6.3, D6.6 and D7.1-D7.5.
Keep their original definitions and bounds. D1.16 needs the absent upstream
inventory. F6 and D6.7 still need an owner-authorized plan update.
D7.7 remains a factory check because this session forbids the full gate.
These are not claims that missing proof passed.

Focused validation of this continuation:

- `cargo test --offline --locked -j 2 --test sverif_thresholds`: four pass.
- The same target with `--no-default-features`: four pass.
- `cargo test --offline --locked -j 2 --lib eigen::tests`: twelve pass.
- The retained sverif, sverif_findings, sverif_formulas and sverif_spectral
  targets pass 65 tests with no ignored test.
- eigen, roots, extrema, mutants_1_eigen and sverif_retained pass 28 tests.
- C replay, callbacks and mutants_1_check pass 16 tests. The compiled C
  smoke caller passes 593 checks. All 15 wasm host tests pass.
- `go test -p 2 -count=1 .` in go passes. Go vet and golangci-lint pass.
- Focused Cargo clippy with warnings as errors passes. The public-doc,
  bibliography, fixture, spec, number-form, parts, formatting and lint-standard
  checks pass. No lint exception was added.

The full gate was not run. These results do not close the remaining F1 audits.

Python replay also passes all eight script checks with the regenerated
fixture_results and uncertainty streams from the wasm fixture_results example.
The ctypes backend uses the rebuilt C library. The first invocation lacked
RICEMATH_CHEB_RESULTS; the rerun supplies both generated streams and passes.
This run does not claim a pyo3 wheel or JavaScript runtime replay.

## Packaged checklist test repair

The retained review finding is repaired. The checklist test counted the
Threshold and finite-entry continuation section as criteria of the last
historical work row. It now stops at the next Markdown section. It keeps
the original row count, criterion count and Given/When/Then checks.

`tests/sverif.rs::followup_criteria_end_before_the_next_markdown_section`
failed before this repair and passes after it. It checks a row both with
and without later notes. It also rejects a missing or malformed criterion.
`recheck_artifacts_cover_the_checklist` failed before the repair and passes
with the actual documents after it.

The report and checklist tests read files at run time from
CARGO_MANIFEST_DIR. When docs/sverif is absent, each prints one skip line
and returns. When that folder exists, the tests still require its files.

Focused proof: `cargo test --offline --locked -j 2 --test sverif --test
sverif_findings` passes 53 and nine tests. The same two targets pass from
the unpacked crate with python3, node and git unavailable. They also pass
when docs/sverif is omitted from that unpacked copy. The checklist test
prints its skip reason in that case. The full gate remains a factory
check under this session's rule. No grade is assigned by this repair.

## Retained review repair and independent extrema proof

The retained Node finding is repaired. The scaled derivative repair changed
`barycentricDerivative([1, 2, 3], 0.5)` from its former rounded result to `1`.
The JavaScript README now shows `1`. This page has no generator. Its existing
`wasm/tests/readme.mjs` test failed at example 36 before the edit and passes
after it. The exact output comparison and all five page checks stay in place.
The plain call stays first in its section. The page footer stays last.

D2.15 is repaired by `fresh_extrema_oracles_both_precisions`. The test failed
with zero extrema rows before the generator change. The generated stream now
has 33 extrema cases per precision. Analytic dyadic power polynomials supply
all stationary points; 60-digit power evaluation selects the minimum and
maximum. NumPy power differentiation and root solving check the candidate
set independently. Zero, positive and negative constants, quadratics, cubics,
a quartic with tied minima, and a line cover three intervals.

The extrema spec gives no tolerance and omits the result order. This proof
uses the public order `[x_min, min, x_max, max]`. Endpoints have zero position
error. Simple stationary points use the existing conditioned root bound on
the derivative. These small dyadic derivatives are exact in both formats.
The value bound adds C7 to the mean-value bound from the coordinate error.
The generator explains every scale; none is selected from Rust error measurements.
This bound applies to these well-conditioned cases. It adds no general
accuracy promise for repeated stationary roots. Exact ties select the first
candidate in coordinate order. Both precisions pass without a core change.

The packaged checklist parser repair remains present. Its regression checks
notes after the historical criteria and still rejects missing or malformed
criteria. The other open rows in the disposition table remain open. Their
listed audits still require implementation; this repair does not close F1
or assign a grade. Page fetching and mutation tests are not run.

Focused validation of this review repair:

- The six SVERIF Rust targets pass 84 tests with no ignored tests. The new
  extrema proof finishes in less than one second.
- `node --test wasm/tests/readme.mjs`, with RICEMATH_CHEB_WASM set to the
  rebuilt release module, passes all five tests. The same command failed
  at example 36 before the page edit.
- Regeneration with `python3 tools/sverif/spectral_points.py`, followed by
  `cmp`, reproduces the whole spectral stream. No old eigen or root data
  row changed. Ruff and focused Clippy pass with no new lint exception.
- Fixture MANIFEST, specs, page rules, parts, number forms, keep files,
  MEX generation and Rust formatting checks pass.
- The isolated unpacked crate passes 64 tests across sverif,
  sverif_findings and sverif_spectral with python3, node and git blocked.
  The same targets pass all 64 tests after docs/sverif is omitted. The
  document checks print their skip reasons. No package manifest is edited.
- The spectral and findings targets also pass all 11 tests with
  `--no-default-features`.

Acceptance proof map: criterion 1 uses
`tests/sverif_findings.rs::every_nonpassing_statement_has_a_disposition`.
Criterion 2 uses `wasm/tests/readme.mjs` and
`tests/sverif_spectral.rs::fresh_extrema_oracles_both_precisions`, each with
an observed failing run before the repair and a passing run after it.
Criterion 3 still needs the factory's full gate. This session does not
claim GATE GREEN. The remaining F1 audits in the table are unfinished
repository work, so the full close-all-findings task remains partial.

## Generator post-check repair

The retained generator type, append and duplicate-body findings are repaired.
`extrema_scales` uses the existing `OracleReal` type alias. It uses mpmath
arithmetic functions for the two operations that its type declarations do
not describe. This keeps the calculation at 60 digits. The two final
extrema cases use one `extend` call.

Both scripts now call `formula_points.main`. This shared entry point sets
precision, writes the supplied header and runs the supplied row writers in
both formats. Each script keeps its own source name, route text and writer
order. No test function or test line is added for this refactor. The reported
test-line count is a note; this repair keeps the existing coverage.

Focused proof:

- `pyright tools/sverif/spectral_points.py tools/sverif/formula_points.py`
  reported five invalid type expressions before the repair. It now reports
  zero errors and zero warnings.
- `refurb tools/sverif/spectral_points.py tools/sverif/formula_points.py`
  reported FURB113 before the repair. It now exits zero.
- Ruff check with `tools/lint/ruff.toml` and Ruff format check pass for both
  generator files. No lint exception is added.
- Running each generator and using `cmp` against its file in
  `tests/sverif/generated/` reproduces the complete output, including headers.
  Importing both modules also confirms
  `spectral_points.main is formula_points.main`.

These changes do not close the remaining audits marked open in the
existing disposition table. They do not assign a grade. The full gate is
reserved for the factory under this session's rule.

The six focused Rust targets (`sverif`, `sverif_findings`, `sverif_formulas`,
`sverif_retained`, `sverif_spectral`, and `sverif_thresholds`) pass all 84
tests with no ignored tests. The retained checklist parser regression passes.
`node --test wasm/tests/readme.mjs`, with RICEMATH_CHEB_WASM set to the local
release module, passes all five checks, including the exact example output.
`mw-test` could not collect Rust tests: it passed `--collect-only` to Cargo.
The focused targets were therefore run directly with
`nice -n 10 cargo test --offline --locked -j 2` and the six `--test` options.

## Retained review proof

The two retained review failures are repaired on this head. No grade is assigned.
The checklist parser stops at the next Markdown section. Its regression is
`tests/sverif.rs::followup_criteria_end_before_the_next_markdown_section`.
The exact WebAssembly example output is `1`. After a fresh release build,
`RICEMATH_CHEB_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_cheb_wasm.wasm"
node --test wasm/tests/readme.mjs` passes all five checks. The test still
compares the complete printed output with the page text.

Criterion 1 now has a direct check for both statement rows and named findings:
`tests/sverif_findings.rs::every_nonpassing_statement_has_a_disposition`.
The finding check reads every OPEN marker, including F5 and F6 in prose.
It requires one row, a known disposition and a nonempty proof or reason.
`finding_dispositions_require_unique_status_and_proof` rejects missing rows,
duplicate rows, unknown dispositions and empty proofs. Its embedded-finding
case failed before the parser repair and passes after it. This is the
criterion 2 proof for this change. The new test takes less than one second.
The error-doc check now reads source files at run time from CARGO_MANIFEST_DIR.
When a checked folder is absent, the document checks print one reason and return.

The open audit rows in the disposition table remain open. This change checks
their recorded reasons; it does not claim that their audits are complete.
Criterion 3 still requires the factory to run the whole gate. This session
must not run it and does not claim a new GATE GREEN result.

Focused validation after this change:

- The six Rust verification targets pass 85 tests with no ignored tests.
- The changed findings target passes ten tests with `--no-default-features`.
- The unpacked crate passes `sverif` and `sverif_findings`: 63 tests with
  python3, node and git blocked. A second extraction omits docs/sverif and
  passes the same 63 tests. Its three document checks print their reasons.
- Clippy for the changed test target and Rust formatting checks pass.
- `tools/gen_keep.py --check`, `tools/gen_number_forms.py --check --complete`
  and `tools/matlab/gen_mex.py --check` pass. The page, fixture MANIFEST and
  spec checks also pass. No generated source or reference value changes.

## Retained Perl derivative snapshot repair

The retained Perl tests 53 and 54 are repaired. Both failed before this repair
in `perl/t/03-part3.t`. The earlier numeric repair changed the two f64 results,
but the Perl compatibility snapshots still held the old bits.

`tests/perl_derivative_pins.rs::perl_derivative_snapshots_match_core_both_precisions`
failed before regeneration. It checks the same calls for both point kinds,
both precisions and lengths one and three. Run
`WRITE_PINS=1 cargo test --offline --locked -j 2 --test perl_derivative_pins`
to regenerate these snapshots from direct Rust calls. This command changed
only the two failing f64 entries. No expected bit string was typed by hand.
The check reads Perl data at run time and prints one skip reason when the
Perl folder is absent from a packaged crate.

These snapshots prove binding agreement. They are not independent accuracy
oracles. The existing `sverif_formulas` and `bary_derivative` tests retain their
independent expected values and bounds. No core formula or bound changes here.
`prove -I perl/lib -r perl/t`, with the rebuilt release C library and the
fresh native replay stream, passes all 1,120 tests in 13 files. Both repaired
tests retain their exact bit comparisons.

The earlier checklist parser and WebAssembly page repairs remain present.
The open audit rows above keep their stated proof gaps. No grade is assigned.
The full gate remains a factory check under this session's rule.

Focused validation of the Perl repair:

- The nine Rust targets (`perl_derivative_pins`, `bary_derivative`, `plain_api`
  and the six SVERIF targets) pass 92 tests, with no ignored tests.
- The new snapshot target and `sverif_findings` pass 11 tests with
  `--no-default-features`.
- The unpacked crate passes 64 tests across `perl_derivative_pins`, `sverif`
  and `sverif_findings`, with python3, node and git blocked. The new snapshot
  target prints its reason when the Perl folder is absent.
- `mw-test wasm/tests/readme.mjs` passes all five tests against the rebuilt
  release WebAssembly module, including the exact printed examples.
- Clippy with warnings as errors, Rust formatting, Perlcritic, Perltidy,
  parts, page, fixture MANIFEST and spec checks pass.
- `tools/gen_keep.py --check`, `tools/gen_number_forms.py --check --complete`
  and `tools/matlab/gen_mex.py --check` pass.

The new test and Perl tests both failed on the old snapshots and pass after
regeneration. This is the repaired-finding proof. The full gate result must
come from the factory; this focused run does not claim GATE GREEN.

## Retained MATLAB derivative snapshot repair

The retained MATLAB failure is repaired. The verbose Octave shape test
failed on the second-kind derivative bit comparison before this repair.
The earlier numeric repair changed that result. The MATLAB compatibility
snapshot still held the previous bits. No core formula changes here.

`tests/matlab_derivative_pins.rs::matlab_derivative_snapshots_match_core`
failed before regeneration. It runs the exact calls in the MATLAB shape
test for both point kinds. Run
`WRITE_PINS=1 cargo test --offline --locked -j 2 --test matlab_derivative_pins`
to regenerate their snapshots from direct Rust calls. This command changes
only the stale second-kind entry. No expected bit string is typed by hand.
The test reads MATLAB data at run time from CARGO_MANIFEST_DIR and prints
one skip reason when the MATLAB folder is absent from a packaged crate.

These snapshots prove binding agreement. They are not independent accuracy
oracles. The `bary_derivative` and `sverif_formulas` tests keep their independent
expected values and bounds. The MATLAB test keeps its exact bit comparison.
The open audit rows above keep their stated proof gaps. No grade is assigned.
The full gate remains a factory check under this session's rule.

Focused validation of the MATLAB repair:

- The six SVERIF targets pass 85 tests with no ignored tests.
- `matlab_derivative_pins`, `perl_derivative_pins` and `bary_derivative`
  pass five tests. The new MATLAB test fails on the old snapshot and passes
  after regeneration. Both derivative point kinds keep exact comparisons.
- The new snapshot target and `sverif_findings` pass 11 tests with
  `--no-default-features`.
- After rebuilding the C library, MEX and native replay stream, the MATLAB
  gate step reports `MATLAB replay: 5711 lines (f64 2857, f32 2854), 0 differences`
  and `run_tests: 0 failed`. Its shape check passes all 12 blocks.
- Clippy with warnings as errors, Rust formatting, parts, page, fixture
  MANIFEST and spec checks pass. `tools/gen_keep.py --check`,
  `tools/gen_number_forms.py --check --complete` and
  `tools/matlab/gen_mex.py --check` pass.

`mw-test tests/matlab_derivative_pins.rs` reports zero collected tests.
The focused Cargo commands above run the named Rust tests directly and
report their test counts. This is not recorded as a passing mw-test run.
Criterion 3 still needs the factory's full gate result. The repaired MATLAB
step does not establish a full `GATE GREEN` result.
The unpacked crate also passes all 64 tests across `matlab_derivative_pins`,
`sverif` and `sverif_findings`, with python3, node and git blocked. A second
extraction without docs/sverif passes the same 64 tests. The new test prints
its reason when the MATLAB folder is absent; the three document checks
print their reasons when docs/sverif is absent.
MISS_HIT style, lint and metric checks pass for `matlab/tests/test_shapes.m`.

## Recheck 4 note

Open after recheck 4: F1 (statement audits listed in report.md), F3 (full gate reserved for the factory), F6 (limit: PLAN.md edit). D1.1 to D1.7 are now proved by their tests. Grade B. The KEY_TAIL rows above remain the follow-up rows.
