I will read the plan and rules, then reproduce the gate failure.
I will find the cause in the allowed code or tests.
I will keep fixtures, gate checks, and the base branch unchanged.
I will run focused tests and the project gate to check the fix.
The five Rust uncertainty tests pass on the initial head. The gate passed prerequisites, fixtures, format, and Clippy; I will check the remaining gate steps before changing source.
The initial head records an earlier green run. Current core tests still pass; I will require a fresh full gate result before treating the task as done.
