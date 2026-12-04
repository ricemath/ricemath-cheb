Implement the Excel metadata generator, manifest, runtime registration, and build script.
Write Node tests first to prove metadata drift, manifest checks, and function coverage.
Keep changes within the named Excel paths, plus this required work note.
Run focused tests and the project gate. Do not publish or change git metadata.
- 2026-12-04T15:10:48Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-fb8dab3d183c43038b9aeec0954f68e0.md, excel/tests/addin.test.ts.
Tests failed before implementation. Added metadata, manifest, runtime, and build; checking focused tests next.
Focused Node tests pass (5/5); TypeScript and the build pass. Full gate started; wasm is not built yet.
Formatting passed; strict ESLint found an empty test mock. Replacing it with callback capture and checking runtime startup.
Runtime test now captures Office readiness and checks real wasm registration when built. Fixed strict mock lint; gate is still running.
Gate stopped at Go staticcheck: its default cache is read-only. Retry with XDG_CACHE_HOME under target; no source fix needed.
Build now copies the real wasm module. Added malformed XML checks; final strict lint and full gate retry are in progress.
Go cache retry passed staticcheck and race tests. Kept the required map test; real wasm startup was also checked before trimming tests to the row limit.
Built output passed a Node smoke check: all files, compiled wrapper imports, 32 associations, and NUM/VALUE error mappings. Full gate is running cross-language checks.
Final Excel metadata, manifest, strict TypeScript, ESLint, and formatting checks pass. Five Node tests pass; waiting for the full gate.
Full gate reached Excel checks after Go, Perl, and MATLAB passed. No dependency, fixture, gate, or wrapper source changed.
All 13 Excel tests and add-in build passed in the full gate. Waiting for XLL lint and its Wine harness; no code work remains.
Gate reached its last test, but Wine could not write /run/user. Retry with XDG_RUNTIME_DIR under target as well as the writable cache.
Retry passed all Excel checks again. XLL lint is running; writable Wine runtime directory is ready for the final harness.
Final: implementation and all 13 Excel tests pass. Full gate is blocked only by the XLL Wine harness: wineserver requires read-only /run/user/1001 despite the runtime override.
