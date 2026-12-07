KEY_TAIL: SVERIF-FIX-R2-1-CORE-FORMULAS
TITLE: Cheb SVERIF check the remaining core api and fresh formulas
SIZE: m
DEPENDS_ON: none
TEXT: F1a: D1 except D1.11 and D1.17, and D2. Existing fresh rows cover only points, mapped evaluation, definite integrals and products. No ignored test exists to turn on. Add named checks for each remaining clause; retain SKIPPED for an unavailable upstream inventory.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the D1 signatures, when tests/sverif.rs compiles explicit module and root calls for both types, then each required signature and constant has a checked assertion.
2. Given independent fresh rows for every D2 formula, when tests/sverif.rs replays both types, then each complete formula meets its spec bound and missing bounds remain explicit.
3. Given no upstream inventory, when the report is read, then D1.16 stays SKIPPED with its source reason.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-EDGES
TITLE: Cheb SVERIF check the remaining core edges and properties
SIZE: m
DEPENDS_ON: none
TEXT: F1b: D3 except D3.23, and D4. No ignored test exists to turn on. Extend tests/sverif.rs with per-slot edges, exact error fields, threshold cases and independent properties. Do not instrument or change core code in this row; report any proof that needs core instrumentation.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both float types and the D3 input slots, when tests/sverif.rs runs, then boundaries and argument-order errors have named fields and observable assertions.
2. Given independent D4 expected values, when tests/sverif.rs runs, then every claimed property has an independent comparison and an unchanged spec bound.
3. Given a check that cannot be observed through the public API, when the report is read, then its statement stays SKIPPED with the required proof named.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-COVERAGE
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

KEY_TAIL: SVERIF-FIX-R2-4-PUBLIC-DOCS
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

KEY_TAIL: SVERIF-FIX-R2-5-VALIDATION-AUDIT
TITLE: Cheb SVERIF complete the remaining validation route audit
SIZE: m
DEPENDS_ON: none
TEXT: F1e and F2: D7.1 to D7.5 and the historical D7.9 restriction. Turn on tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows after generator filtering removes the 18 reused rows. Audit the oracle dependency routes, rounded f32 inputs, tolerance scales, skip reasons and observable assertions. Distinguish historical checklist-authoring scope from recheck scope.
Files it may change: tests/sverif.rs, docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public numeric routine, when the route audit is recorded in docs/sverif/report.md, then O, X or the explicit S substitute, and P are named for both types without claiming unavailable routes pass.
2. Given assertion helpers and specs, when their bounds and rounding are compared, then each missing scale or unsupported claim is named in docs/sverif/report.md.
3. Given the historical D7.9 statement, when its artifact scope is checked, then its original row and this recheck are distinguished with evidence.
4. Given generator output, when tests/sverif.rs::fresh_rows_do_not_reuse_fixture_rows runs without ignore, then no fresh row is contained in an existing fixture row.
