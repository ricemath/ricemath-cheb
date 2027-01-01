Read the repository rules and the retained check findings.
Fix the spectral generator type annotations and repeated appends.
Reuse the generator command entry point and run focused checks.
Keep the full gate for the factory, as this session requires.
Reproduced five Pyright type errors. Reused OracleReal and the formula generator entry point; next check byte-identical output and focused tests.
Both generators reproduce their checked streams byte for byte. Pyright exposed two missing mpmath operator types; use its arithmetic functions for those operations. mw-test cannot collect Rust targets, so use focused cargo targets directly.
Node README checks pass all five tests. Pyright now reports zero errors. Recorded the generator repairs and kept the remaining audits open; waiting for the focused Rust and lint checks.
