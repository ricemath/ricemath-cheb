//! Search helper (temporary).

use ricemath_cheb::{roots, Interval};

#[test]
fn search_linear() {
    let mut s: u64 = 0x1234_5678_9abc_def0;
    let mut found = 0;
    for _ in 0..200_000 {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let a = (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let b = 1.0 + (s >> 11) as f64 / (1u64 << 53) as f64 * 7.0;
        let c = [a, b];
        let mut out = [0.0_f64; 1];
        let mut work = [0.0_f64; 3];
        let n = roots(Interval::unit(), &c, &mut out, &mut work).unwrap();
        if n == 1 && out[0].to_bits() != (-a / b).to_bits() {
            println!("MISMATCH a={:e} ({:#x}) b={:e} ({:#x}) got={:e} q={:e}", a, a.to_bits(), b, b.to_bits(), out[0], -a / b);
            found += 1;
            if found > 3 {
                break;
            }
        }
    }
    println!("found {found}");
}
