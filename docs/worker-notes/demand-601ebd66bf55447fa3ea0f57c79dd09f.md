I will inspect the C ABI and the Perl distribution before I add the bindings.
I will write focused Perl tests first, then add table-driven calls and error records.
I will check missing C exports and use only the exact exceptions authorized for this row.
I will run the focused tests and the project gate, and record any blocker here.
The C header already has all 18 routines in both precisions. The local Perl library path has both dependencies. The CodeGraph index has no code symbols, so I read the named repository files directly.
- 2026-12-04T02:29:36Z launcher: no commit for 60 s; 1730 s elapsed. Files changed so far: docs/worker-notes/demand-601ebd66bf55447fa3ea0f57c79dd09f.md, perl/t/02-part2.t.
The first Perl test fails on the base because series_add is absent. The table, C records, call adapter, and error classes are now written. Next I will verify native calls and add bit comparisons.
The base test failure is confirmed. I corrected the FFI signed integer type and use object-preserving croak for lint compliance. I will compare all mutable buffers and scalar results against a direct Rust run.
- 2026-12-04T02:32:09Z launcher: no commit for 60 s; 1883 s elapsed. Files changed so far: docs/worker-notes/demand-601ebd66bf55447fa3ea0f57c79dd09f.md, perl/MANIFEST, perl/lib/Math/RiceMath/Cheb.pm, perl/lib/Math/RiceMath/Cheb/Error.pm, perl/lib/Math/RiceMath/Cheb/FFI.pm, perl/t/02-part2.t.
The first native Perl call passes. I am generating exact reference bits with a direct Rust executable. The adapter copies writable buffers only after success and creates a new detail record per call.
All 72 numeric bit comparisons pass, including scratch buffers and complex eigenvalues. Error checks exposed a Perl croak parsing issue, now corrected with explicit parentheses. The full gate is running.
Near the final five minutes: exact Rust bits pass. I trimmed C string padding in error fields, corrected the eigen error expectation, and compressed generated test data to stay within the row line limit.
The new Perl file passes 151 assertions in 0.3 seconds; perlcritic and perltidy pass. The unchanged part-1 test fails because this installed Test2::V0 does not export require_ok. I will not change the protected test without owner direction.
The full gate stopped at the Go staticcheck cache because its default cache is read-only. I reran it with caches under /tmp. NEEDS_OWNER.json requests permission for the unrelated part-1 require_ok assertion fix.
- 2026-12-04T02:37:15Z launcher: no commit for 60 s; 2189 s elapsed. Files changed so far: docs/worker-notes/demand-601ebd66bf55447fa3ea0f57c79dd09f.md, perl/MANIFEST, perl/lib/Math/RiceMath/Cheb.pm, perl/lib/Math/RiceMath/Cheb/Error.pm, perl/lib/Math/RiceMath/Cheb/FFI.pm, perl/t/02-part2.t.
Final check: 151 new Perl assertions, changed-file perlcritic, perltidy, and POD checks pass. Rust, C, WebAssembly, and Go tests pass. The gate rerun has reached Go cross-builds; the unchanged part-1 require_ok failure still needs owner scope approval. No gate or part-1 test edit was made.
