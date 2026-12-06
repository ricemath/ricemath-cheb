# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base: bb863078ea324c23553cd21b2481feeaea3cd4b7. Oracle: mpmath 1.4.1 in target/sverif-venv (the pinned 1.3.0 was not available; one download only). Route X (upstream): SKIPPED, no upstream source or numpy available offline; the upstream column of fresh_points.tsv is `-`.

Scope of this run: the session had 30 turns. Only the statements marked yes were checked. Every other statement is SKIPPED (finding F1). No statement was found wrong.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this session (see F1) |
| D1.2 | SKIPPED | not checked in this session (see F1) |
| D1.3 | SKIPPED | not checked in this session (see F1) |
| D1.4 | SKIPPED | not checked in this session (see F1) |
| D1.5 | SKIPPED | not checked in this session (see F1) |
| D1.6 | SKIPPED | not checked in this session (see F1) |
| D1.7 | SKIPPED | not checked in this session (see F1) |
| D1.8 | SKIPPED | not checked in this session (see F1) |
| D1.9 | SKIPPED | not checked in this session (see F1) |
| D1.10 | SKIPPED | not checked in this session (see F1) |
| D1.11 | SKIPPED | not checked in this session (see F1) |
| D1.12 | SKIPPED | not checked in this session (see F1) |
| D1.13 | SKIPPED | not checked in this session (see F1) |
| D1.14 | SKIPPED | not checked in this session (see F1) |
| D1.15 | SKIPPED | not checked in this session (see F1) |
| D1.16 | SKIPPED | not checked in this session (see F1) |
| D1.17 | SKIPPED | not checked in this session (see F1) |
| D1.18 | SKIPPED | not checked in this session (see F1) |
| D2.1 | yes | fresh_points.tsv rows chebyshev_points_first/second, f64 and f32, within 4 eps (tests/sverif.rs fresh_points_*) |
| D2.2 | SKIPPED | not checked in this session (see F1) |
| D2.3 | yes | fresh eval_series_on rows on [-1,1], [0,4], [1000,1001] within 16 eps (csum+dterm) |
| D2.4 | SKIPPED | not checked in this session (see F1) |
| D2.5 | SKIPPED | not checked in this session (see F1) |
| D2.6 | SKIPPED | not checked in this session (see F1) |
| D2.7 | yes | fresh definite_integral rows only (derivative and integral not checked) |
| D2.8 | yes | fresh series_multiply prefixes, lengths 3..13, within 16 eps csum |
| D2.9 | SKIPPED | not checked in this session (see F1) |
| D2.10 | SKIPPED | not checked in this session (see F1) |
| D2.11 | SKIPPED | not checked in this session (see F1) |
| D2.12 | SKIPPED | not checked in this session (see F1) |
| D2.13 | SKIPPED | not checked in this session (see F1) |
| D2.14 | SKIPPED | not checked in this session (see F1) |
| D2.15 | SKIPPED | not checked in this session (see F1) |
| D2.16 | SKIPPED | not checked in this session (see F1) |
| D3.1 | SKIPPED | not checked in this session (see F1) |
| D3.2 | SKIPPED | not checked in this session (see F1) |
| D3.3 | SKIPPED | not checked in this session (see F1) |
| D3.4 | SKIPPED | not checked in this session (see F1) |
| D3.5 | yes | tests/sverif.rs dod_edges_*: equal, reversed, NaN, infinite endpoints are errors |
| D3.6 | SKIPPED | not checked in this session (see F1) |
| D3.7 | SKIPPED | not checked in this session (see F1) |
| D3.8 | SKIPPED | not checked in this session (see F1) |
| D3.9 | SKIPPED | not checked in this session (see F1) |
| D3.10 | SKIPPED | not checked in this session (see F1) |
| D3.11 | SKIPPED | not checked in this session (see F1) |
| D3.12 | SKIPPED | not checked in this session (see F1) |
| D3.13 | SKIPPED | not checked in this session (see F1) |
| D3.14 | SKIPPED | not checked in this session (see F1) |
| D3.15 | SKIPPED | not checked in this session (see F1) |
| D3.16 | SKIPPED | not checked in this session (see F1) |
| D3.17 | SKIPPED | not checked in this session (see F1) |
| D3.18 | SKIPPED | not checked in this session (see F1) |
| D3.19 | SKIPPED | not checked in this session (see F1) |
| D3.20 | SKIPPED | not checked in this session (see F1) |
| D3.21 | SKIPPED | not checked in this session (see F1) |
| D3.22 | SKIPPED | not checked in this session (see F1) |
| D3.23 | SKIPPED | not checked in this session (see F1) |
| D3.24 | SKIPPED | not checked in this session (see F1) |
| D3.25 | SKIPPED | not checked in this session (see F1) |
| D3.26 | SKIPPED | not checked in this session (see F1) |
| D4.1 | yes | tests/sverif.rs points_properties_*: rising and antisymmetric for n=2,3,16,33,100 |
| D4.2 | SKIPPED | not checked in this session (see F1) |
| D4.3 | SKIPPED | not checked in this session (see F1) |
| D4.4 | SKIPPED | not checked in this session (see F1) |
| D4.5 | SKIPPED | not checked in this session (see F1) |
| D4.6 | SKIPPED | not checked in this session (see F1) |
| D4.7 | SKIPPED | not checked in this session (see F1) |
| D4.8 | SKIPPED | not checked in this session (see F1) |
| D4.9 | SKIPPED | not checked in this session (see F1) |
| D4.10 | SKIPPED | not checked in this session (see F1) |
| D4.11 | SKIPPED | not checked in this session (see F1) |
| D4.12 | SKIPPED | not checked in this session (see F1) |
| D4.13 | SKIPPED | not checked in this session (see F1) |
| D4.14 | SKIPPED | not checked in this session (see F1) |
| D4.15 | SKIPPED | not checked in this session (see F1) |
| D5.1 | SKIPPED | not checked in this session (see F1) |
| D5.2 | SKIPPED | not checked in this session (see F1) |
| D5.3 | SKIPPED | not checked in this session (see F1) |
| D5.4 | SKIPPED | not checked in this session (see F1) |
| D5.5 | SKIPPED | not checked in this session (see F1) |
| D5.6 | SKIPPED | not checked in this session (see F1) |
| D5.7 | SKIPPED | not checked in this session (see F1) |
| D5.8 | SKIPPED | not checked in this session (see F1) |
| D5.9 | SKIPPED | not checked in this session (see F1) |
| D5.10 | SKIPPED | not checked in this session (see F1) |
| D5.11 | SKIPPED | not checked in this session (see F1) |
| D5.12 | SKIPPED | not checked in this session (see F1) |
| D5.13 | SKIPPED | not checked in this session (see F1) |
| D5.14 | SKIPPED | not checked in this session (see F1) |
| D5.15 | SKIPPED | not checked in this session (see F1) |
| D5.16 | SKIPPED | not checked in this session (see F1) |
| D5.17 | SKIPPED | not checked in this session (see F1) |
| D5.18 | SKIPPED | not checked in this session (see F1) |
| D6.1 | SKIPPED | not checked in this session (see F1) |
| D6.2 | SKIPPED | not checked in this session (see F1) |
| D6.3 | SKIPPED | not checked in this session (see F1) |
| D6.4 | SKIPPED | not checked in this session (see F1) |
| D6.5 | SKIPPED | not checked in this session (see F1) |
| D6.6 | SKIPPED | not checked in this session (see F1) |
| D6.7 | SKIPPED | not checked in this session (see F1) |
| D7.1 | SKIPPED | not checked in this session (see F1) |
| D7.2 | SKIPPED | not checked in this session (see F1) |
| D7.3 | SKIPPED | not checked in this session (see F1) |
| D7.4 | SKIPPED | not checked in this session (see F1) |
| D7.5 | SKIPPED | not checked in this session (see F1) |
| D7.6 | yes | fresh_points.tsv drops any row whose numbers all lie in one fixture row |
| D7.7 | yes | tools/gate.sh run with run-local folders, see below |
| D7.8 | SKIPPED | not checked in this session (see F1) |
| D7.9 | SKIPPED | not checked in this session (see F1) |

## Other checks

- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` printed nothing.
- Docs: `python3 -I tools/lint/check_fn_docs.py` printed `function docs: ok`. A read of each doc: SKIPPED.
- API list: `cargo public-api` is not installed: SKIPPED. Coverage: `cargo llvm-cov` is installed but was not run: SKIPPED (not correctness evidence).
- Bindings (D5): replay tests were not read: SKIPPED.
- Gate: `XDG_CACHE_HOME=<run-local> bash tools/gate.sh` exits 0, last line GATE GREEN. With a TMPDIR inside the source tree, matlab/tests/test_pkg.m fails (`out_dir must be outside the source tree`), so the run-local TMPDIR advice of the row cannot be used.
- `cargo test --offline --test sverif`: 8 passed, 0 ignored. `-- --ignored` runs no test: no finding of grade C, D or F.

## Findings

F1 (grade B): SKIPPED statements. All statements marked SKIPPED above; reasons: turn budget (D1.x, D2.2, D2.4-D2.6, D2.9-D2.16, D3.x except D3.5, D4.x except D4.1, D5.x, D6.x, D7.x except D7.6 and D7.7), route X upstream missing, mpmath 1.4.1 instead of 1.3.0, public-api and coverage tools not run.

## Tools that were missing

- mpmath (not in the repository; installed into target/sverif-venv from one download), numpy, upstream source, cargo public-api.

SVERIF: B 2026-12-06 bb863078ea324c23553cd21b2481feeaea3cd4b7
