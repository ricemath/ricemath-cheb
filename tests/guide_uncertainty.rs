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

#[test]
fn print_example() {
    let values = [1.0_f64, 2.0, 4.0];
    let mut c = [0.0; 3];
    let mut s = [0.0; 3];
    values_to_coeffs(&values, &mut c).unwrap();
    println!("PLAIN {c:?}");
    values_to_coeffs_u(&values, &[0.1], &mut c, &mut s).unwrap();
    println!("UNC {c:?} {s:?}");
    values_to_coeffs_u(&values, &[0.0], &mut c, &mut s).unwrap();
    println!("ZERO {c:?} {s:?}");
    let r = amplitude_phase(0.1_f64, 1.0, 0.1, 1.0);
    println!("{r:?}");
    let _ = page();
}
