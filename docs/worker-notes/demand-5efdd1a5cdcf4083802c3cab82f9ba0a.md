I will inspect the replay guard assertions and compare them with the reported failures.
I will reproduce the cause with a focused Rust test before I change the guard.
I will keep numerical results and fixture data unchanged unless evidence requires a numerical fix.
I will run the project gate and record the outcome.

The eight messages report hard-coded replay row counts, not numerical errors. I will make coverage checks follow the selected fixture rows.

The baseline replay guard passed all 21 tests. The fix replaces fixed counts with selected fixture counts and adds growth and empty-selection checks.

All 23 focused tests pass. Oracle regeneration is unavailable because both installed Python commands lack mpmath. The project gate is running.

An isolated run with each generated fixture table repeated twice reproduced exactly the eight reported count failures in the original guard. The updated guard passed all 23 tests on those same expanded tables. No new numeric values were made.
