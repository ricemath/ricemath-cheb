KEY_TAIL: SVERIF-FIX-1-CORE-STATEMENT-CHECKS
TITLE: Cheb SVERIF fix 1: check the core statements that SVERIF-2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Add tests for D2.2, D2.4 to D2.6, D2.9 to D2.16 and D3.1 to D3.4, D3.6 to D3.26 with fresh points from tools/sverif/fresh_points.py. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points for derivative, integral, barycentric and transforms, when `cargo test --offline --test sverif` runs, then every row is within the spec bound.
2. Given the error variants of D3.26, when each is triggered by a public call, then its name and fields match C3.
3. Given the report, when it is read, then each statement of D2 and D3 is yes or no with evidence.

KEY_TAIL: SVERIF-FIX-2-BINDINGS-DOCS-CHECKS
TITLE: Cheb SVERIF fix 2: check the bindings and docs that SVERIF-2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Read each binding replay test present on the base (D5.1 to D5.18) and the docs rules D6.1 to D6.7; name each function or error variant not covered. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the binding replay tests, when they are read, then each uncovered function or variant is named in the report.
2. Given each public item, when its doc is read, then units, f32 rule and citation are yes or no in the report.
