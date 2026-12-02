use ricemath_cheb::calculus::{derivative_at, derivative_n, integral_between};
use ricemath_cheb::Interval;

#[test]
fn constant() {
    // Given a constant, when calculus runs, then its derivative is zero.
    let iv = Interval::unit();
    assert_eq!(derivative_at(iv, &[1.0_f64], 0.0), Ok(0.0));
    let mut out = [1.0];
    derivative_n(iv, &[1.0], 1, &mut out).unwrap();
    assert_eq!(out, [0.0]);
    assert_eq!(integral_between(iv, &[1.0], -1.0, 1.0), Ok(2.0));
}
