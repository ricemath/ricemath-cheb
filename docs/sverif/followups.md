KEY_TAIL: SVERIF-FIX-R2-1-INTERPOLATION-CONSTRUCTION
TITLE: Cheb SVERIF check interpolation and construction statements
SIZE: m
DEPENDS_ON: none
TEXT: F1a and F1b: points, transforms, evaluation, barycentric values and derivatives, fixed and adaptive construction. Cover their D1 to D4 statements with fresh independent checks. No ignored test exists to turn on. Keep unproved clauses explicit, including upstream inventory limits.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both float types, when tests/sverif.rs compiles the interpolation and construction API calls, then their module and root signatures match the specs.
2. Given fresh rounded inputs, when tests/sverif.rs checks transforms, interpolation and construction, then each complete formula meets its unchanged spec bound.
3. Given edge and property cases for these modules, when tests/sverif.rs runs, then each checked D3 and D4 clause has an observable assertion and an independent expected result.

KEY_TAIL: SVERIF-FIX-R2-2-ALGEBRA-CALCULUS
TITLE: Cheb SVERIF check algebra and calculus statements
SIZE: m
DEPENDS_ON: none
TEXT: F1a and F1b: algebra, monomial conversion, calculus, quadrature, quotient and composition. Cover their D1 to D4 statements with fresh independent checks. No ignored test exists to turn on. Obtain an independent bound where a spec gives none; do not widen a bound.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both float types, when tests/sverif.rs compiles algebra and calculus calls, then their signatures match the specs.
2. Given fresh rational series and independent formulas, when tests/sverif.rs runs, then algebra, conversion, calculus and quadrature checks meet the unchanged bounds.
3. Given length, finite-input, orientation and work-size cases, when tests/sverif.rs runs, then each checked error field and property has an observable assertion.

KEY_TAIL: SVERIF-FIX-R2-3-EIGEN-ROOTS
TITLE: Cheb SVERIF check eigenvalue root and extrema statements
SIZE: m
DEPENDS_ON: none
TEXT: F1a and F1b: eigenvalues, roots and extrema, including their D1 to D4 statements. No ignored test exists to turn on. Check independent spectra and stationary points, trimming and filtering thresholds, argument checks and ordering. Report proof that needs core instrumentation; do not change core code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both float types, when tests/sverif.rs compiles the eigenvalue, root and extrema calls, then their signatures match the specs.
2. Given independent fresh spectra, roots and extrema, when tests/sverif.rs runs, then counts, positions, ordering and values meet the unchanged spec bounds.
3. Given QR budgets and root threshold cases, when tests/sverif.rs runs or the report is read, then each checked clause has evidence and each unavailable internal observation remains SKIPPED with its reason.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-COVERAGE
TITLE: Cheb SVERIF check the remaining binding functions and errors
SIZE: m
DEPENDS_ON: none
TEXT: F1c: D5.1 to D5.18. The retained inventory names missing replay and error checks, including rm_cheb_version, NoConvergenceError and PanicError. No ignored test exists to turn on. Add independent replay for the declared binding surface and a shared fresh input stream. Do not add a future binding.
Files it may change: capi/tests/, wasm/tests/, python/tests/, go/, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each present binding surface, when its existing replay test runs, then every declared numeric function and reachable error category has a named check against independent expected results.
2. Given the same rounded fresh input stream, when tests/sverif.rs and the binding replay tests run, then values, counts, ordering and error categories agree within their route bounds.
3. Given the report, when D5.17 and D5.18 are read, then each is yes with complete evidence or remains open with its exact missing checks.

KEY_TAIL: SVERIF-FIX-R2-5-PUBLIC-DOCS
TITLE: Cheb SVERIF complete the public item documentation checks
SIZE: m
DEPENDS_ON: none
TEXT: F1d: D6.1 to D6.7. Units no, f32 rule no and Citation no remain in the report. No ignored test exists to turn on. Read each public item and binding helper, correct the named omissions and check each use example. Do not invent a citation locator or change a numeric algorithm.
Files it may change: src/, capi/include/ricemath_cheb.h, wasm/js/cheb.d.ts, go/, python/, docs/, tests/sverif.rs, tests/doc_examples.rs
Limits: docs and checked examples only; no numeric algorithm changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item, when its docs are read, then units, valid range, f32 rule and truthful source status are recorded with item-specific evidence in docs/sverif/report.md.
2. Given every public use example, when tests/doc_examples.rs and the existing binding example tests run, then each example compiles and asserts its documented result.
3. Given the release and API docs, when D6.4 to D6.7 are checked, then limits and present binding scope match the base and missing citations stay explicit.

KEY_TAIL: SVERIF-FIX-R2-6-VALIDATION-AUDIT
TITLE: Cheb SVERIF complete the remaining validation route audit
SIZE: m
DEPENDS_ON: none
TEXT: F1e, F2, F3 and F4: D7.1 to D7.5 and the historical D7.9 restriction. Turn on tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows after generator filtering removes the 18 reused rows. Audit the oracle dependency routes, rounded f32 inputs, tolerance scales, skip reasons and observable assertions. Distinguish historical checklist-authoring scope from recheck scope.
Files it may change: tests/sverif.rs, docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, matlab/tests/test_pkg.m
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public numeric routine, when the route audit is recorded in docs/sverif/report.md, then O, X or the explicit S substitute, and P are named for both types without claiming unavailable routes pass.
2. Given assertion helpers and specs, when their bounds and rounding are compared, then each missing scale or unsupported claim is named in docs/sverif/report.md.
3. Given the historical D7.9 statement, when its artifact scope is checked, then its original row and this recheck are distinguished with evidence.
4. Given generator output, when tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows runs without ignore, then no fresh row is contained in an existing fixture row.
5. Given the required run-local TMPDIR, when matlab/tests/test_pkg.m runs in the gate, then its valid package output uses a supported temporary location and the gate ends with GATE GREEN.
6. Given a supported writable Wine environment, when the XLL harness and the full gate run, then the harness passes and the final gate line is GATE GREEN; record the command and result in docs/sverif/report.md.
