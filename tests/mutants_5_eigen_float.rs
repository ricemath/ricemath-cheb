//! Scratch search.
#[test]
fn scratch_search() {
    use ricemath_cheb::Interval;
    let mut s: u64 = 999;
    let mut found = 0;
    let xs = [-1.0 + f64::EPSILON / 2.0, -1.0 + f64::EPSILON, -1.0 + 2.0 * f64::EPSILON];
    for _ in 0..3_000_000 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a = ((s >> 11) as f64 / (1u64 << 53) as f64) * 20.0 - 10.0;
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b = a + ((s >> 11) as f64 / (1u64 << 53) as f64) * 20.0 + 1e-9;
        let iv = Interval::new(a, b).unwrap();
        for &x in &xs {
            let t = iv.from_unit(x);
            if t < a && found < 5 {
                found += 1;
                println!("FOUND a={a:?} b={b:?} x={x:?} t={t:?}");
            }
        }
    }
    println!("found {found}");
}
