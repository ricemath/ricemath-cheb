//! Keep MATLAB compatibility snapshots in sync with direct Rust calls.
//! These bits prove binding agreement, not independent numerical accuracy.
//! Run with `WRITE_PINS=1` to refresh after a verified core change.

use ricemath_cheb::barycentric::{barycentric_derivative, barycentric_derivative_first};

#[test]
fn matlab_derivative_snapshots_match_core() {
    // Given binding snapshots, when Rust runs the same calls, then all bits match.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("matlab");
    if !dir.is_dir() {
        println!("matlab absent in this package; binding snapshot check skipped");
        return;
    }
    let path = dir.join("tests/test_shapes.m");
    let source = std::fs::read_to_string(&path).expect("read MATLAB snapshots");
    let write = std::env::var_os("WRITE_PINS").is_some();
    let mut updated = source.clone();
    for (name, value) in [
        (
            "barycentric_derivative",
            barycentric_derivative(&[1.0, 2.0, 3.0], 0.5_f64).unwrap(),
        ),
        (
            "barycentric_derivative_first",
            barycentric_derivative_first(&[1.0, 2.0, 3.0], 0.5_f64).unwrap(),
        ),
    ] {
        let prefix = format!(
            "%! cases{{end+1}} = {{@() ricemath.cheb.{name}([1 2 3], 0.5), ...\n%!                '"
        );
        assert_eq!(
            source.matches(&prefix).count(),
            1,
            "one snapshot for {name}"
        );
        let stored = source
            .split_once(&prefix)
            .unwrap()
            .1
            .split_once('\'')
            .unwrap()
            .0;
        let bits = format!("{:016X}", value.to_bits());
        if !write {
            assert_eq!(stored, bits, "{name}: regenerate with WRITE_PINS=1");
        }
        updated = updated.replace(&format!("{prefix}{stored}'"), &format!("{prefix}{bits}'"));
    }
    if write {
        std::fs::write(path, updated).expect("write MATLAB snapshots");
    }
}
