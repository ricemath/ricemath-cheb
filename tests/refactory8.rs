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

#[test]
fn unpacked_package_clean_and_test_use_the_local_dependency() {
    // Given an offline package, when Cargo cleans and tests it, then both calls use the local patch.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).expect("read the gate");
    let start = gate
        .find("(cd \"$pkg_tmp\"/unpacked/ricemath-cheb-*")
        .expect("the unpacked package command exists");
    let end = gate[start..]
        .find(" > \"$pkg_out\"")
        .expect("the package command ends with output redirection");
    // Run the real shell command with a Cargo probe. No package build is needed for this check.
    let probe = r#"
set -eu
ROOT="$1"
pkg_tmp="$ROOT"
pkg_bin="$PATH"
pkg_target="$ROOT/target/package-test"
cd() { :; }
cargo() {
    operation="$1"
    shift
    patched=false
    while [ "$#" -gt 0 ]; do
        if [ "$1" = --config ]; then
            shift
            [ "$1" = "patch.crates-io.ricemath-core.path=\"$ROOT/vendor/generated/num-core\"" ] || return 1
            patched=true
        fi
        shift
    done
    if [ "$patched" != true ]; then
        echo "cargo $operation has no local dependency patch" >&2
        return 1
    fi
    echo "$operation"
}
"#;
    let output = std::process::Command::new("bash")
        .args([
            "-c",
            &format!("{probe}\n{}", &gate[start..start + end]),
            "package-probe",
        ])
        .arg(root)
        .output()
        .expect("run the package command probe");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "clean\ntest\n");
}
