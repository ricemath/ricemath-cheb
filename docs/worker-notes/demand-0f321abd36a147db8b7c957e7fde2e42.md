Continue the MATLAB binding implementation at the retained source head.
Fix the generator type error and reduce the authored code to the stated line budget.
Run focused generator and MATLAB checks, then the project gate.
Resolve only the authorized lint blockers; preserve product behavior and existing gate steps.
Generator default type fixed. Current MATLAB implementation plus gate additions totals 390 lines; focused checks and full gate are next.
Focused checks pass: pyright has zero errors, ruff is clean, generated files match, Octave reports zero failures, and retained Perl lint is clean.
First gate stopped at staticcheck because the default cache is read-only. Rerun with writable checkout-local cache paths; no gate change.
Checkout-local caches clear the staticcheck failure. Generated-file mutation is rejected with a diff. The full gate is running Go race tests.
