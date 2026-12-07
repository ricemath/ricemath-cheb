//! Scratch search.
#[test]
fn scratch_search() {
    use ricemath_cheb::{roots, Interval};
    let iv = Interval::new(-1.0_f32, 1.0).unwrap();
    let mut s: u64 = 12345;
    let mut found = 0;
    for _ in 0..2_000_000 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let c0 = (((s >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0) as f32 * 1e-3;
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let c1 = (((s >> 11) as f64 / (1u64 << 53) as f64) + 1.0) as f32 * 1e-3;
        let mut out = [0.0_f32; 1];
        let mut work = [0.0_f32; 3];
        let k = roots(iv, &[c0, c1], &mut out, &mut work).unwrap();
        if k == 1 && out[0] != -c0 / c1 && found < 5 {
            found += 1;
            println!("FOUND {:?} {:?} got {:?} want {:?}", c0.to_bits(), c1.to_bits(), out[0], -c0 / c1);
        }
    }
    println!("found {found}");
}
