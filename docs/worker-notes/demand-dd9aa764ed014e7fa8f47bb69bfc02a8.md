# Worker notes: CHEB-PLATFORM-TESTS-PASS-ON-ALPINE-MACOS-AND-WINDOWS

- Plan: fix the Alpine job script in .github/ (bash array -> set -- with one .crate check), add a gate test that runs sh -n on the Alpine script text.
- Plan: in wasm/src/lib.rs tests, compare status_name text via CStr::from_ptr instead of pointer address; grep wasm/ and capi/ tests for other address comparisons.
- Run only focused tests for changed files, not the whole gate.
