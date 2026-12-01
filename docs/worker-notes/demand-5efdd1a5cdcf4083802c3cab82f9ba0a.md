I will inspect the replay guard assertions and compare them with the reported failures.
I will reproduce the cause with a focused Rust test before I change the guard.
I will keep numerical results and fixture data unchanged unless evidence requires a numerical fix.
I will run the project gate and record the outcome.

The eight messages report hard-coded replay row counts, not numerical errors. I will make coverage checks follow the selected fixture rows.

The baseline replay guard passed all 21 tests. The fix replaces fixed counts with selected fixture counts and adds growth and empty-selection checks.

All 23 focused tests pass. Oracle regeneration is unavailable because both installed Python commands lack mpmath. The project gate is running.

An isolated run with each generated fixture table repeated twice reproduced exactly the eight reported count failures in the original guard. The updated guard passed all 23 tests on those same expanded tables. No new numeric values were made.

The first full gate ended with GATE GREEN, including 4163 native/WebAssembly calls with equal bits. I added a point-set count check so weight coverage counts sets, not point entries. The final gate will check this last change.

Final validation: all 24 focused tests pass; the final full gate exits 0 and ends with GATE GREEN. Fixture hashes and the validation report match. The final expanded-table run passes. Numerical code, tolerances, and committed fixtures remain unchanged. The 10x oracle generation was not run because mpmath is unavailable. Work is complete.
