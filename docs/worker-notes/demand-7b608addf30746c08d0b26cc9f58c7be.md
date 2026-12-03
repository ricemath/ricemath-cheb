I will inspect the roots code and the existing mutation work.
I will add tests for observable boundary cases and internal helpers.
I will check representative mutations and record equivalent changes.
I will keep production code fixed and run the project gate.
- 2026-12-03T09:44:45Z launcher: no commit for 61 s; 245 s elapsed. Files changed so far: docs/worker-notes/demand-7b608addf30746c08d0b26cc9f58c7be.md, python/ricemath_cheb/__init__.py, python/ricemath_cheb/__init__.pyi, python/ricemath_cheb/_errors.py, python/ricemath_cheb/_functions.py, python/ricemath_cheb/_native.py, python/tests/test_part1.py, python/tests/test_part2.py.
The mutation tool is installed. The first run needed a target folder; the run now tests 188 mutations with two workers. Added public boundary tests and private helper tests.
All five new tests pass in under 0.01 seconds. The public checks cover both float types. The first mutation run is still in progress; next I will compare its survivors with the new tests.
Clippy found narrowing casts in the exact-value test. Replaced them with the Float conversion method. Production code is unchanged.
The baseline confirmed the MAX_ORDER boundary survivor. I stopped that run to avoid repeating the old suite for every mutation. Started the full 188-mutation run with the new tests; the packet supplies the prior 42 survivors.
Added a cubic with exact dyadic roots to check that the public search calls polishing before interval mapping. The mutation run and full Rust test run are in progress.
The full Rust tests and clippy passed. The final mutation baseline failed because the filesystem filled during compilation. I will use builds without debug data or incremental data and run the roots-related test targets for mutation checks.
The disk failure was confined to /tmp. Restarted the full mutation command with a temporary folder under target/. Added the equivalent degree-one polishing case to the report, with counts pending measured results.
An exact-bit assertion for the unmapped cubic was too strict: rounding leaves small errors even after polishing. I removed that assertion and am finding a polynomial whose exact-root error clearly detects skipped polishing.
Found a cubic with exact roots -1/2, -1/4, 1/4. Its raw eigenvalue error is 12 epsilons; polishing reduces it below one epsilon. Replaced the strict-bit test with this exact-math bound and removed the temporary search test.
Restarted mutation verification with the stable cubic test. All builds use the checkout filesystem for temporary mutation data. Next I will review surviving mutations and complete the report counts.
The revised cubic test passes, and clippy passes. The full mutation run is building its baseline; the gate is also in progress. All new tests take less than 0.1 seconds.
- 2026-12-03T09:53:36Z launcher: no commit for 60 s; 775 s elapsed. Files changed so far: docs/mutants/2-roots.md, docs/worker-notes/demand-7b608addf30746c08d0b26cc9f58c7be.md, python/ricemath_cheb/__init__.py, python/ricemath_cheb/__init__.pyi, python/ricemath_cheb/_errors.py, python/ricemath_cheb/_functions.py, python/ricemath_cheb/_native.py, python/tests/test_part1.py, python/tests/test_part2.py, src/roots.rs, tests/mutants_2_roots.rs.
Mutation verification continues with the stable tests. I checked the result counters and survivor list; the gate is also in progress.
The full-suite mutation run is too slow for the session limit. Restarted all 188 mutations with library, roots, extrema, and mutation test targets. The gate still runs the full test suite and all project checks.
Checked the focused mutation run and gate progress. No production edits are needed; verification continues.
- 2026-12-03T09:55:44Z launcher: no commit for 62 s; 904 s elapsed. Files changed so far: docs/mutants/2-roots.md, docs/worker-notes/demand-7b608addf30746c08d0b26cc9f58c7be.md, python/ricemath_cheb/__init__.py, python/ricemath_cheb/__init__.pyi, python/ricemath_cheb/_errors.py, python/ricemath_cheb/_functions.py, python/ricemath_cheb/_native.py, python/tests/test_part1.py, python/tests/test_part2.py, src/roots.rs, tests/mutants_2_roots.rs.
Checked the focused mutation run and gate progress. No production edits are needed; verification continues.
Checked the focused mutation run and gate progress. No production edits are needed; verification continues.
The gate passed Rust, C, and WebAssembly, then failed because the staticcheck cache is read-only. Restarted it with XDG_CACHE_HOME under target/. The focused mutation baseline passed.
The mutation tool applied trailing target flags only to test execution, and still rebuilt every integration test. Restarted with --cargo-arg target flags so both build and test use the four relevant targets. Limited its jobserver to two tasks.
- 2026-12-03T09:59:28Z launcher: no commit for 60 s; 1128 s elapsed. Files changed so far: docs/mutants/2-roots.md, docs/worker-notes/demand-7b608addf30746c08d0b26cc9f58c7be.md, python/ricemath_cheb/__init__.py, python/ricemath_cheb/__init__.pyi, python/ricemath_cheb/_errors.py, python/ricemath_cheb/_functions.py, python/ricemath_cheb/_native.py, python/tests/test_part1.py, python/tests/test_part2.py, src/roots.rs, tests/mutants_2_roots.rs.
Checked mutation result counters, survivors, and timeouts. The focused build flags are in use. The full gate is still being checked.
Checked mutation result counters, survivors, and timeouts. The focused build flags are in use. The full gate is still being checked.
Checked mutation result counters, survivors, and timeouts. The focused build flags are in use. The full gate is still being checked.
Checked mutation result counters, survivors, and timeouts. The focused build flags are in use. The full gate is still being checked.
The first 24 mutations were caught. Enabled incremental compilation on the checkout filesystem and resumed with --iterate, which keeps the caught results. This reduces repeated compile work without changing tests or mutation selection.
- 2026-12-03T10:03:47Z launcher: no commit for 62 s; 1386 s elapsed. Files changed so far: docs/mutants/2-roots.md, docs/worker-notes/demand-7b608addf30746c08d0b26cc9f58c7be.md, python/ricemath_cheb/__init__.py, python/ricemath_cheb/__init__.pyi, python/ricemath_cheb/_errors.py, python/ricemath_cheb/_functions.py, python/ricemath_cheb/_native.py, python/tests/test_part1.py, python/tests/test_part2.py, src/roots.rs, tests/mutants_2_roots.rs.
Checked the resumed mutation run and full gate. The report counts remain provisional until the survivor review is complete.
Checked the resumed mutation run and full gate. The report counts remain provisional until the survivor review is complete.
