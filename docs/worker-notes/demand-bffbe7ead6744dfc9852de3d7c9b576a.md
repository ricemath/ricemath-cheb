I will check the C API boundary mutant and add a focused regression test.
I will keep production code unchanged and use only the permitted test and report paths.
I will validate the mutant, run the workspace tests, and run the project gate.
The survivor changes the byte-length bound in private check. I will test that helper without making a huge slice.
Added safe f32 and f64 unit tests at the byte bound, below it, above it, and with null pointers. Focused tests and the first mutation run are in progress.
Both focused tests pass in 0.00 seconds. Added the mutant report and the reason for testing the private helper.
- 2026-12-04T02:49:05Z launcher: about 60 s to the time limit of 40 minutes; 2342 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-1-check.md, docs/worker-notes/demand-bffbe7ead6744dfc9852de3d7c9b576a.md.
The first full mutation run reproduced MISSED at check line 216 (> to >=). The new tests are in the working tree; the run uses its earlier copy.
The first mutation sweep is still running. It has reported only the supplied boundary survivor so far.
First sweep completed: 49 mutants, 1 missed, 43 caught, 5 unviable. Starting the full sweep with the new tests.
