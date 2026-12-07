KEY_TAIL: SVERIF-FIX-R3-1-OPEN-F1-F3
TITLE: Cheb SVERIF close the open F1 and F3 findings
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D5.17, D5.18, D6.4, D6.5, D6.7 rows) and F3 (test_pkg conflict with a run-local TMPDIR). No ignored test exists to turn on. Add direct O checks for the 16 original names in C, Node and Python, and an item-by-item doc read. Run the gate with the run-local TMPDIR and record the result.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the run-local TMPDIR, when tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN.
2. Given the 16 original names, when the C, Node and Python replays run, then each has a direct oracle assertion.
3. Given the public items, when the doc read is done, then D6.4, D6.5 and D6.7 are yes or have a named defect.
