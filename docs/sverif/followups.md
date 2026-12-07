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
