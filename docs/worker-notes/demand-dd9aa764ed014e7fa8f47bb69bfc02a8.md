# Worker notes: CHEB-PLATFORM-TESTS-PASS-ON-ALPINE-MACOS-AND-WINDOWS

- Plan: confirm Alpine `set --` and wasm `CStr::from_ptr` fixes are at head; fix the red gate step (unpacked package tests).
- Gate failure: tests/ci_alpine_script.rs uses include_str! on .github/workflows/release-ci.yml, which is not in the crate package.
- Fix: add "!/tests/ci_alpine_script.rs" to the Cargo.toml exclude list (same as the other repo-only tests). No test deleted.
- Next: grep for other address comparisons in wasm/ and capi/ tests; run the focused test; commit.
