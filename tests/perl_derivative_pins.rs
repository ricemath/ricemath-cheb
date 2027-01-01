//! Keep the Perl compatibility snapshots in sync with direct Rust calls.
//! These bits are binding expectations, not an independent numerical oracle.
//! Run with `WRITE_PINS=1` to refresh them after a verified core change.

use ricemath_cheb::barycentric::{barycentric_derivative, barycentric_derivative_first};

#[test]
fn perl_derivative_snapshots_match_core_both_precisions() {
    // Given stored binding bits, when Rust runs the same calls, then every bit matches.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("perl");
    if !dir.is_dir() {
        println!("perl absent in this package; binding snapshot check skipped");
        return;
    }
    let path = dir.join("t/03-part3.t");
    let source = std::fs::read_to_string(&path).expect("read Perl snapshots");
    let (code, data) = source.split_once("__DATA__\n").expect("Perl data marker");
    let write = std::env::var_os("WRITE_PINS").is_some();
    let mut updated = data.to_string();
    for n in [1, 3] {
        let values = if n == 1 {
            &[3.0][..]
        } else {
            &[1.0, 2.0, 4.0][..]
        };
        let values_f32 = if n == 1 {
            &[3.0_f32][..]
        } else {
            &[1.0_f32, 2.0, 4.0][..]
        };
        for (name, bits) in [
            (
                "barycentric_derivative",
                format!(
                    "{:016x}",
                    barycentric_derivative(values, 0.25_f64).unwrap().to_bits()
                ),
            ),
            (
                "barycentric_derivative_first",
                format!(
                    "{:016x}",
                    barycentric_derivative_first(values, 0.25_f64)
                        .unwrap()
                        .to_bits()
                ),
            ),
            (
                "barycentric_derivative_f32",
                format!(
                    "{:08x}",
                    barycentric_derivative(values_f32, 0.25_f32)
                        .unwrap()
                        .to_bits()
                ),
            ),
            (
                "barycentric_derivative_first_f32",
                format!(
                    "{:08x}",
                    barycentric_derivative_first(values_f32, 0.25_f32)
                        .unwrap()
                        .to_bits()
                ),
            ),
        ] {
            let key = format!("{name}\t{n}\t");
            let rows: Vec<_> = data
                .split([';', '\n'])
                .filter(|row| row.starts_with(&key))
                .collect();
            assert_eq!(rows.len(), 1, "one binding snapshot for {name}, n={n}");
            if !write {
                assert_eq!(
                    rows[0].strip_prefix(&key).unwrap(),
                    bits,
                    "{name}, n={n}: stale Perl bits; regenerate with WRITE_PINS=1"
                );
            }
            updated = updated.replace(rows[0], &format!("{key}{bits}"));
        }
    }
    if write {
        std::fs::write(path, format!("{code}__DATA__\n{updated}")).expect("write Perl snapshots");
    }
}
