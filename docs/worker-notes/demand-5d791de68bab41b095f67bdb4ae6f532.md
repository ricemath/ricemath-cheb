I will add interval extrema for a Chebyshev series.
I will first prove that the new test fails on the base.
I will generate reference data from the permitted oracle definitions.
I will check the focused tests and the full gate.
The base test failed at the missing import. The routine now checks inputs and uses derivative roots.
The oracle uses mpmath and numpy. Sympy is absent and is not needed. I added replay and grid checks for both types.
Both focused tests pass. The T_n identity check uses the unit interval; mapped replay uses its stated 64 eps value bound.
- 2026-12-02T05:22:16Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/worker-notes/demand-5d791de68bab41b095f67bdb4ae6f532.md, spec/extrema.yaml, src/roots.rs, tests/data/extrema.tsv, tests/data/extrema_f32.tsv, tests/extrema.rs, tools/oracle/gen_extrema.py.
The gate passed the workspace tests. It is checking no_std, documentation, C, and WebAssembly next.
Done. The focused tests pass, and the full gate ended with GATE GREEN. No push or publish ran.
