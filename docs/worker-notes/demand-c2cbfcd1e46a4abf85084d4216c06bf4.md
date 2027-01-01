Implement CHEB-NUMBER-FORMS-WASM from the fixed work packet.
Read the rules and existing bindings. Use the number-form table to generate wrappers and types.
Add coverage and boundary tests. Keep plain binding behavior unchanged.
Run focused tests and lint steps. The session prohibits the full gate.
Confirmed the table and C ratio declarations exist. Added the first regression test before implementation; next generate suffix methods and types from the table.
Wrote the generator and checked conversions. Native f32 calls do the arithmetic; rounded ratio and integer forms reject unsafe bigint conversion. The first run needs the wasm build artifact.
The first bigint boundary regression passes. Generated method names match declarations. Added package files, page examples and the focused gate step; next expand table-driven coverage and check Excel integration.
Added register-driven calls for every form and explicit zero denominator, i64 overflow, unsafe integer, f32 overflow and mixed-input cases. Running these now before further changes.
Table coverage found the integer adaptive tolerance becomes zero. Tests now compare matching domain errors as well as values. Moved runtime coverage after the wasm build; generator drift stays in step 12.
All number-form calls and boundary cases pass in under one second. Page tests found their old single-file package copy; updating it for the generated assets and shared Number types documentation. Started fixture replay and workspace clippy.
Fixture replay passed: 5,711 calls have equal bits, including both float types. Workspace clippy with warnings as errors passed. Checking package examples and language lint, then tightening overload and coverage checks.
Kept optional f32 uncertainty overloads and added regressions for them. Fixed callback conversion so ratio forms keep double precision; added a direct callback comparison. No core or fixture changes.
All 21 Excel tests pass, including 2,803 fixture lines and wrapper coverage. Wasm and Excel language lint pass. Final checks cover generated drift, page examples, npm package contents and repository text rules.
Npm package test first hit the read-only default cache; rerunning with a cache under target/. The gate loads parts after the wasm build, so all number-form checks now share the required step 12. Added installed-package calls for all three endings.
Installed-package tests now pass with the local cache. All five number-form tests pass; confirmed the initial ratio-form assertion fails on the pinned base. Documented the C equivalents of the three tested f32 uncertainty overloads and removed their completed language gaps.
Final focused verification is running. Full-gate execution remains reserved for the factory by the session rule; no gate failure is hidden. The implementation and all requested tests are written.
The pinned-base execution probe received truncated source text from git show. A source-presence assertion confirms the base lacks evalSeriesRatio; it cannot pass the new method-presence test. No source file changed for this probe.
Final state: all requested code and tests are written. Number-form tests (5), README tests (5), package tests (5), Excel tests (21), 5,711-call fixture replay, type checks, focused gate step 12, fmt, workspace clippy, Ruff and lint checks pass. The full gate is reserved for factory validation.
