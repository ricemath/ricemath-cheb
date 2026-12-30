//! scratch
use ricemath_cheb::*;
#[test]
fn p() {
    let mut s: u64 = 11;
    let mut num = |lo: f64, hi: f64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; lo + (hi - lo) * f64::from(u32::try_from(s >> 32).unwrap()) / 4294967296.0 };
    for _ in 0..2000 {
        let (r1, r2, r3) = (num(-0.9, -0.3), num(-0.1, 0.2), num(0.4, 0.9));
        let iv = Interval::unit();
        let (mut c, mut work) = ([0.0; 8], [0.0; 8]);
        from_fn(|t| (t - r1) * (t - r2) * (t - r3), iv, &mut c, &mut work).unwrap();
        let (mut out, mut work) = ([0.0; 7], [0.0; 64]);
        let n = roots(iv, &c, &mut out, &mut work).unwrap();
        if (out[0]-r1).abs() > 1e-9 { eprintln!("BAD {r1} {r2} {r3} -> {n} {:?} c={:?}", &out[..n], c); return; }
    }
}
