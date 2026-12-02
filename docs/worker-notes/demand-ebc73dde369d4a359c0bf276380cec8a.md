Implement stateless C error codes and preserve the WebAssembly record behavior.
Read the project plan and provenance before code changes.
Write failing tests first, then change only the named task files.
Run focused tests and the project gate; record results here.
- 2026-12-02T07:37:03Z launcher: no commit for 61 s; 241 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/threads.rs, docs/worker-notes/demand-ebc73dde369d4a359c0bf276380cec8a.md.
New tests failed on the base because both decoding functions were absent. Added the code helper and moved the record into wasm; next update the replay and C tests.
The C unit and callback tests pass. The fixture replay exposed whitespace in the test function-name lookup; fixed the lookup and added the C checks and wasm layout test.
All focused Rust tests pass, including cross-thread decoding and wasm layout checks. Clippy found missing safety comments and test unwraps; corrected them without new lint exceptions.
- 2026-12-02T07:41:07Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: capi/examples/example.c, capi/include/ricemath_cheb.h, capi/src/lib.rs, capi/tests/callbacks.rs, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/c-api.md, docs/wasm.md, docs/worker-notes/demand-ebc73dde369d4a359c0bf276380cec8a.md, wasm/examples/fixture_results.rs, wasm/src/lib.rs.
- 2026-12-02T07:42:08Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: capi/examples/example.c, capi/include/ricemath_cheb.h, capi/src/lib.rs, capi/tests/callbacks.rs, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/c-api.md, docs/wasm.md, docs/worker-notes/demand-ebc73dde369d4a359c0bf276380cec8a.md, wasm/examples/fixture_results.rs, wasm/src/lib.rs.
- 2026-12-02T07:43:10Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: capi/examples/example.c, capi/include/ricemath_cheb.h, capi/src/lib.rs, capi/tests/callbacks.rs, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/c-api.md, docs/wasm.md, docs/worker-notes/demand-ebc73dde369d4a359c0bf276380cec8a.md, wasm/examples/fixture_results.rs, wasm/src/lib.rs.
