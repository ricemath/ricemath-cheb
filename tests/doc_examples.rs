//! Every Rust code block of README.md, one test per block, using the crate root API only.

#[test]
fn readme_quick_start() {
    use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
    // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
    let iv = Interval::new(0.0_f64, 2.0).unwrap();
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work).unwrap();
    let y = eval_series_on(iv, &coeffs[..len], 1.5).unwrap(); // 2.25
    let area = definite_integral(iv, &coeffs[..len]).unwrap(); // 8/3
    assert!((y - 2.25).abs() < 1e-12);
    assert!((area - 8.0 / 3.0).abs() < 1e-12);
}

#[test]
fn readme_find_real_roots() {
    use ricemath_cheb::{Interval, roots};
    // The series 0.25 T_0 + 1.0 T_1 on [-1, 1] is 0.25 + x. Its root is -0.25.
    let mut out = [0.0_f64; 1];
    let mut work = [0.0_f64; 3];
    let count = roots(Interval::unit(), &[0.25, 1.0], &mut out, &mut work).unwrap();
    assert_eq!(count, 1);
    assert!((out[0] + 0.25).abs() < 1e-12);
}

#[test]
fn readme_error_handling() {
    // A NaN input gives an Error, not a panic.
    let r = ricemath_cheb::eval_series(&[1.0_f64, 2.0], f64::NAN);
    assert!(matches!(r, Err(ricemath_cheb::Error::InvalidInput { .. })));
}
