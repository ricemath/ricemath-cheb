Inspect the existing C number forms and the number-form register.
Add generated forms and tests only where the register permits them.
Check dependent language generators for new C types and names.
Run focused tests and lint steps; the factory runs the full gate.
The C header already has all f32 forms. Added failing coverage and checked-input tests. Generate ratio and i64 exports with caller scratch; exclude the adaptive callback form with a page reason.
- 2027-01-01T04:54:20Z launcher: no commit for 61 s; 152 s elapsed. Files changed so far: capi/tests/number_forms.rs, capi/tests/pages.rs, docs/worker-notes/demand-daa10ef963a24f0d9a143bb0a21f90b6.md, tests/api_names.rs.
The new tests fail on the missing exports, as required. The generator now renders complete export names and uses the existing boundary helpers to retain argument error details.
Existing C fixture replay passes, including f32. Added exact-input exports and language deferrals. Expanding generated example coverage and clearing strict lint findings before final checks.
Generated 20 ratio and i64 exports and example tests. The shared language check passes for 13 languages. Corrected the scratch test to use its actual fourth-argument error position. Remaining work is focused lint and boundary verification.
Ruff and the lint policy checker pass. Adjusted generated safety comments for rustfmt expansion. The first mw-test calls rejected a split jobs argument; rerun with --jobs=2 and explicit file selection.
Focused Rust tests and existing C oracle tests pass. PHP coverage and all affected generator checks pass. Final checks include the release export list and Java, Kotlin and Swift coverage; no full gate runs in this worker.
Workspace clippy passes with warnings denied. Release exports match the C header. Java, Kotlin, PHP and Swift coverage checks pass; Swift executed three coverage tests. Added a compact table of absent forms to both C pages. Final focused checks run after the last documentation and lint edits.
Finished: generated exports, tests, documentation and binding exclusions are written. Focused C/Rust tests, fixture integrity, generator checks, header syntax, export parity and language coverage pass. Formatting, workspace clippy, Ruff and lint policy checks pass. The full gate remains for the factory as instructed.
