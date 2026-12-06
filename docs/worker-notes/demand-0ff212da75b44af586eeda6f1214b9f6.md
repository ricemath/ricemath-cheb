I will add tests for the listed roots, eigenvalue, algebra, construction, point, and transform mutations.
I will keep production code and fixtures unchanged.
I will check equivalent mutations and loop limits from the code.
I will run focused tests and the project gate, and record results.
The mutation tool found 972 mutations; it is running with two workers to meet the CPU limit. Several guard mutations appear equivalent because finite float exponents cannot reach the guard limits.
I added focused tests for work errors, overflow error names, signed node zeros, extrema scale, and signed-zero endpoint ties. The first focused test run is compiling.
All six initial tests passed. I tightened the transform checks and added a test that a linear extrema search does not write work. The first gate stopped on formatting; formatting is fixed and the gate is running again.
The report now classifies all 26 listed mutations and all five timeout loops. I stopped the broad scan after 11 caught mutations because its full test suite is too slow for this session; the focused scan covers exactly the 26 listed mutations.
Clippy and the repository lint checks passed. The gate is building the C library. The focused mutation run has started testing after its baseline passed.
The seven final tests pass in 0.00 seconds. The focused scan reports the expected equivalent algebra division mutation. A separate scan checks the linear extrema test added after the first scan copied the files.
I checked the endpoint map and corrected the signed-zero tie input: an interior stationary point must round to zero, since exact endpoint maps preserve the original sign. The revised test uses the smallest normal half-width and exact binary coefficients.
The focused scan found that prepare's division mutation is equivalent: prefix_mut repeats the original length check before writes. I corrected the report to 14 killed and 12 equivalent.
Focused mutation progress: total_mutants: 14, caught: 5, missed: 9, timeout: 0. The gate and tie checks continue.
Focused mutation progress: total_mutants: 17, caught: 7, missed: 10, timeout: 0. The gate and tie checks continue.
Focused mutation progress: total_mutants: 20, caught: 8, missed: 12, timeout: 0. The gate and tie checks continue.
Focused mutation progress: total_mutants: 24, caught: 8, missed: 16, timeout: 0. The gate and tie checks continue.
Focused mutation progress: total_mutants: 26, caught: 10, missed: 16, timeout: 0. The gate and tie checks continue.
The final signed-zero test catches all four tie mutations. The focused checks establish 14 killed and 12 equivalent. Workspace tests and validation report checks passed; the gate continues in no_std mode.
The gate is still running. Mutation checks are complete for all 26 listed cases. No source file has changed.
The gate stopped at Go staticcheck because the default cache is read-only. Rust, no_std, C, and WebAssembly checks passed. I will rerun the gate with writable caches under /tmp.
- 2026-12-06T09:01:58Z launcher: no commit for 60 s; 885 s elapsed. Files changed so far: docs/mutants/3-roots-eigen.md, docs/worker-notes/demand-0ff212da75b44af586eeda6f1214b9f6.md, tests/mutants_3_roots_eigen.rs.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The gate rerun uses writable caches and is still running. The final tests catch 14 listed mutations; 12 have code-based equivalence reasons.
The second gate reached the XLL Wine harness, then failed because /run/user/1000 is read-only. I will use XDG_RUNTIME_DIR under /tmp for the next full gate run. The earlier language checks passed.
- 2026-12-06T09:07:01Z launcher: no commit for 60 s; 1188 s elapsed. Files changed so far: docs/mutants/3-roots-eigen.md, docs/worker-notes/demand-0ff212da75b44af586eeda6f1214b9f6.md, tests/mutants_3_roots_eigen.rs.
The full gate is running with writable cache and runtime directories. No production code changed; all targeted mutation checks are finished.
The full gate is running with writable cache and runtime directories. No production code changed; all targeted mutation checks are finished.
The full gate is running with writable cache and runtime directories. No production code changed; all targeted mutation checks are finished.
Wine still used /run/user/1000 with XDG_RUNTIME_DIR set. The gate passed through Excel and stopped only at the XLL Wine harness. I will check the gate's Wine environment before another run.
Final: seven tests pass in under one second; targeted scans prove 14 killed and 12 equivalent. No src file changed. The full 972-mutant sweep remains unfinished. Every gate check before Wine passed, but the final Wine harness cannot create its server directory on the read-only runtime filesystem, even with XDG_RUNTIME_DIR and TMPDIR set. Work is complete; full-sweep and Wine validation remain limited by this environment.
