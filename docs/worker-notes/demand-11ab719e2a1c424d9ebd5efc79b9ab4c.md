I will inspect the eigenvalue mutant test and the retained implementation.
I will find why its child process fails on cross targets.
I will make a source change that addresses the cause and keep fixture values and tolerances fixed.
I will run the focused tests and the project gate.
The base test starts its target executable without the Cargo runner. The retained worker avoids that. QEMU and all three cross linkers are present; I will reproduce the base failure, then verify the repair. I will also expose and test the QR step budget in the source without changing arithmetic.
The base s390x test fails at status.success(): its nested QEMU launch cannot find /lib/ld64.so.1. The retained host test passes. The new source budget test first failed to compile before the budget parameter existed; I have now added a finite step iterator and kept deflation outside that budget.
The new source test passes: zero QR steps return NoConvergence, and one step returns the Jordan roots with exact bits. Full crate tests are now running under QEMU for s390x, aarch64, and riscv64gc. The total diff remains below 400 changed lines.
