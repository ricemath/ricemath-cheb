# Worker notes: CHEB-MUTANTS-7-EIGEN-FLOAT-ALGEBRA-CONSTRUCT-ROOTS

Plan: read the 13 missed mutant sites (eigen scale_to_unit/reflector, float f64_to_f32, algebra series_to_monomial,
construct prepare, roots), write killing tests in tests/mutants_7_eigen_float.rs or #[cfg(test)] modules,
document equivalent and timeout mutants in docs/mutants/7-eigen-float.md, then run tools/gate.sh.
Why: the mutation run shows these lines are not covered by any test.

- Started: reading code sites.
