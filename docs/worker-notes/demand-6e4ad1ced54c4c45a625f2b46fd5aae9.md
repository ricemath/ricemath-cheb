I will check the six XLL gaps against the current wrappers and coverage rules.
I will add wrappers or record the technical limits of cell functions.
I will update the generated language list and run the affected checks.
The factory will run the full gate, as the task forbids it in this session.
The guide excludes four callback routines. I added a failing harness check for the two cell-safe functions, with replay from plain_api.tsv and degree edge cases.
The first link missed native Windows libraries. I changed the focused build command to read the libraries from cargo rustc, as the gate does. The C library build and fixture result run passed.
The harness failed on the base DLL because the two exports were absent. Both wrappers and four callback exception rows are now written. I removed a help-word false match without changing the coverage checker.
The XLL harness passed with 43 registrations and no replay differences. The core sets the maximum Remez degree to 50; I aligned the guard, guide and boundary tests with that limit.
The coverage check, its self-test, the page check and repository basics passed. I am running XLL static analysis and the focused exception test; mw-test supplies Cargo offline flags itself.
Static analysis rejected integer sscanf and a C include suffix in the new test. I changed the parser to check strtod end pointers and moved the included test to gaps.h. No lint exception was added.
The mw-test wrapper selected no Rust tests for this C change, so it gave no test evidence. The C harness passed all 2803 replay rows. I split its new parser from the boundary checks to meet the complexity limit.
Final checks passed: strict XLL build, clang-tidy, cppcheck, C harness (43 registrations, 2803 replay rows and 83 reference rows), coverage and its self-test, pages, basics, parts and diff whitespace. The base comparison proves exactly six gap removals and no additions. Work is complete; the factory must run the full gate.
