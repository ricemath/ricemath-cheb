# Worker notes: CHEB-MUTANTS-7-EIGEN-FLOAT-ALGEBRA-CONSTRUCT-ROOTS

Plan: read the 13 missed mutant sites (eigen scale_to_unit/reflector, float f64_to_f32, algebra series_to_monomial,
construct prepare, roots), write killing tests in tests/mutants_7_eigen_float.rs or #[cfg(test)] modules,
document equivalent and timeout mutants in docs/mutants/7-eigen-float.md, then run tools/gate.sh.
Why: the mutation run shows these lines are not covered by any test.

- Started: reading code sites.
- Read all 13 sites: each is equivalent (disjoint bit masks, unreachable guards, take() that saturates, error repeated by prefix_mut, reflector conditions always false).
- roots d>1 -> d>=1: made the change by hand, a 200k-case search found no difference, change undone.
- The background cargo-mutants run was refused (permission). Did not retry; the doc is based on reading the code and the hand mutation.
- Wrote tests/mutants_7_eigen_float.rs (3 boundary tests, pass) and docs/mutants/7-eigen-float.md (13 equivalent, 5 timeouts analysed).
- Next: tools/gate.sh.
- cargo fmt put the import list in a new order; fixed. tools/gate.sh: GATE GREEN. src/ is the same as the base. Done; the cargo-mutants rerun was not done (permission refused).
- 2026-12-08T04:53:32Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/7-eigen-float.md, docs/worker-notes/demand-bea7e8cf4ef54b14b37da49aae69d31e.md, tests/mutants_7_eigen_float.rs.
- 2026-12-08T04:54:33Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/mutants/7-eigen-float.md, docs/worker-notes/demand-bea7e8cf4ef54b14b37da49aae69d31e.md, tests/mutants_7_eigen_float.rs.
- 2026-12-08T04:55:33Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/7-eigen-float.md, docs/worker-notes/demand-bea7e8cf4ef54b14b37da49aae69d31e.md, tests/mutants_7_eigen_float.rs.
- 2026-12-08T04:56:33Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/7-eigen-float.md, docs/worker-notes/demand-bea7e8cf4ef54b14b37da49aae69d31e.md, tests/mutants_7_eigen_float.rs.
