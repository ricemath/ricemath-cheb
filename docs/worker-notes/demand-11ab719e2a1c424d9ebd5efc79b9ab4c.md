I will inspect the eigenvalue mutant test and the retained implementation.
I will find why its child process fails on cross targets.
I will make a source change that addresses the cause and keep fixture values and tolerances fixed.
I will run the focused tests and the project gate.
The base test starts its target executable without the Cargo runner. The retained worker avoids that. QEMU and all three cross linkers are present; I will reproduce the base failure, then verify the repair. I will also expose and test the QR step budget in the source without changing arithmetic.
The base s390x test fails at status.success(): its nested QEMU launch cannot find /lib/ld64.so.1. The retained host test passes. The new source budget test first failed to compile before the budget parameter existed; I have now added a finite step iterator and kept deflation outside that budget.
The new source test passes: zero QR steps return NoConvergence, and one step returns the Jordan roots with exact bits. Full crate tests are now running under QEMU for s390x, aarch64, and riscv64gc. The total diff remains below 400 changed lines.
The repaired stagnation test passes under s390x QEMU, as does the new budget test. The full s390x fixture tests are still running and have passed the eigenvalue replay. Next I will check all fixture result bits against the base source and run the gate.
The complete s390x crate suite and doctests pass. The aarch64 suite is running; its new budget boundary test passes. I will finish the cross runs before changing any source for the base bit comparison.
The full aarch64 suite passes. The riscv64gc suite is now running and its eigenvalue fixture replay passes. No fixture or tolerance has changed.
All three complete cross-target suites pass, including doctests and the original failing input. The fixture bit comparison is running through the existing native fixture emitter. It compares the current output with the base eigen source and restores the current source in a finally block.
The direct base read was truncated by the command wrapper. I instead reversed the small source diff, ran the native fixture emitter, and restored the current source. All fixture result bits match the base. I am now running tools/gate.sh.
The 4,164 native fixture calls have identical base and current result bits (sha256 1043b3e4ba8a868c2baae9c99eb1356942940e7a3958e17ec4e3e62f1d0973c4). The gate has passed fixture checks, format checks, clippy, and lint checks; its test stages are running.
The gate passed Rust, C, WebAssembly, and no_std checks, then staticcheck failed because its cache path is read-only. I will rerun the unchanged gate with writable XDG_CACHE_HOME and GOLANGCI_LINT_CACHE paths under target/.
The gate rerun has passed staticcheck, golangci-lint, and Go race tests with the writable cache paths. The last Go cross builds are running. The code changes and all three QEMU suites are complete; no fixture, tolerance, dependency, or public signature changed.
