I will implement the calculus row in its three assigned files.
I will first add replay and identity tests and confirm that they fail.
I will use the mathematical recurrences in the spec without new dependencies.
I will run the focused tests and the project gate, then record the result.
The new test failed with unresolved imports before implementation. I wrote the three recurrences and marked the spec implemented. Next I will check replay results and input boundaries.
All five focused tests pass for f32 and f64. The boundary tests cover error order, unchanged output on error, and MAX_LEN input. The full gate is running; protected paths have no diff.
Complete: tools/gate.sh exited 0 and ended with GATE GREEN. All replay, identity, boundary, no_std host, lint, and doc checks passed. The microcontroller target check was skipped because the target is not installed. No fixtures or shared helpers changed.
