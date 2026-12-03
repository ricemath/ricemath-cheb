I will inspect the eigenvalue mutant test and the retained implementation.
I will find why its child process fails on cross targets.
I will make a source change that addresses the cause and keep fixture values and tolerances fixed.
I will run the focused tests and the project gate.
The base test starts its target executable without the Cargo runner. The retained worker avoids that. QEMU and all three cross linkers are present; I will reproduce the base failure, then verify the repair. I will also expose and test the QR step budget in the source without changing arithmetic.
