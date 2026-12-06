//! Lint regression checks for the wasm and C boundaries.

#[test]
fn boundary_lint_exceptions_are_removed() {
    // Given both boundaries, when their attributes are read, then the listed exceptions are gone.
    for source in [
        include_str!("../wasm/src/lib.rs"),
        include_str!("../capi/src/lib.rs"),
    ] {
        assert!(!source.contains("#[expect("));
        assert!(!source.contains("#![expect("));
    }
    // Given the baseline, when boundary entries are read, then both counts have reached zero.
    for line in include_str!("../tools/lint/baseline.txt").lines() {
        assert!(!line.starts_with("wasm/src/lib.rs "));
        assert!(!line.starts_with("capi/src/lib.rs "));
    }
}
