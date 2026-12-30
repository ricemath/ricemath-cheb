//! Given the guide `docs/guide/numbers-with-an-uncertainty.md`, when its Rust example runs, then each
//! output line is on the page.

use ricemath_cheb::uncertainty::{amplitude_phase, values_to_coeffs_u};
use ricemath_cheb::values_to_coeffs;

fn page() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/guide/numbers-with-an-uncertainty.md"
    ))
    .expect("guide page")
}

/// The page holds each output line of the examples.
#[test]
fn rust_examples_match_page() {
    let page = page();
    let values = [1.0_f64, 2.0, 4.0];
    let mut c = [0.0; 3];
    let mut s = [0.0; 3];
    values_to_coeffs(&values, &mut c).unwrap();
    let plain = format!("{:.4} {:.4} {:.4}", c[0], c[1], c[2]);
    assert!(page.contains(&format!("coeffs {plain}")));
    assert!(page.contains(&format!("plain {plain}")));
    values_to_coeffs_u(&values, &[0.1], &mut c, &mut s).unwrap();
    assert!(page.contains(&format!("value {:.4} {:.4} {:.4}", c[0], c[1], c[2])));
    assert!(page.contains(&format!("std   {:.4} {:.4} {:.4}", s[0], s[1], s[2])));
    values_to_coeffs_u(&values, &[0.0], &mut c, &mut s).unwrap();
    assert!(page.contains(&format!("exact {:.4} {:.4} {:.4}", s[0], s[1], s[2])));
    assert_eq!(s, [0.0; 3]);
    let r = amplitude_phase(0.1_f64, 1.0, 0.1, 1.0);
    assert!(page.contains(&format!("{}\n```", r.is_err())));
}
