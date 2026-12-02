Repair the retained Go calculus and Clenshaw review findings.
Inspect the existing implementation and preserve its public API and tests.
Change only the four task files, plus this required worker note.
Run focused race tests and tools/gate.sh to prove the result.
The supplied CodeGraph index has no Go symbols; inspected the named files directly. Reproducing the four retained lint findings before edits.
Reproduced all four lint failures. Replaced error assertions with errors.As, preallocated replay rows, and split the maximum-length boundary checks into a helper without changing coverage.
