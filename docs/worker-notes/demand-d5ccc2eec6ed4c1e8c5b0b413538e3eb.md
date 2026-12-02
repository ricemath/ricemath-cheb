Repair the retained Go calculus and Clenshaw review findings.
Inspect the existing implementation and preserve its public API and tests.
Change only the four task files, plus this required worker note.
Run focused race tests and tools/gate.sh to prove the result.
The supplied CodeGraph index has no Go symbols; inspected the named files directly. Reproducing the four retained lint findings before edits.
Reproduced all four lint failures. Replaced error assertions with errors.As, preallocated replay rows, and split the maximum-length boundary checks into a helper without changing coverage.
Lint now reports zero issues. Full Go race tests exposed an existing replay-count mismatch: calculus2 reports 21 value rows, but the test expects 20. Checking the data and Rust replay before correction.
Confirmed calculus2 has 21 value rows and six error rows; fixed the stale expected count and added an error-row count assertion. Fixture files remain unchanged.
All Go race tests now pass, including both calculus fixture replays and boundary checks. golangci-lint reports zero issues. The full project gate is still running.
The gate passed Rust, C, and WebAssembly checks, then staticcheck failed because its default cache is read-only. Rerunning the unchanged gate with writable temporary tool caches.
With temporary cache paths, the gate passed staticcheck, golangci-lint (zero issues), and Go race tests. Waiting for benchmark and cross-build steps.
Complete: tools/gate.sh exited 0 and ended with GATE GREEN, using temporary cache paths for the sandbox. All four retained lint findings and the calculus2 replay count failure are fixed; no production code or fixtures changed.
