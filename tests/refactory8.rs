//! Lint regression checks for the wasm and C boundaries.

/// The text of a joined file: `None` in a package that has no tools/parts.py.
fn joined(name: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").is_file() {
        return None;
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(root)
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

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
    for line in joined("tools/lint/baseline.txt")
        .unwrap_or_default()
        .lines()
    {
        assert!(!line.starts_with("wasm/src/lib.rs "));
        assert!(!line.starts_with("capi/src/lib.rs "));
    }
}
