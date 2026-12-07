//! Tests that kill mutants of `series_extrema` (src/roots.rs) that the other tests do not catch.
//!
//! The other mutants of this row are equivalent; see `docs/mutants/5-eigen-float.md`.

use ricemath_cheb::roots::series_extrema;
use ricemath_cheb::{Interval, derivative, eval_series_on, roots};

// An interval on which `from_unit` maps a unit point just above -1 to a value just below `a`
// (found by a search of random intervals; any interval with this property serves).
const A: f64 = 7.860_682_532_429_561;
const B: f64 = 8.843_684_006_322_517;

/// The quadratic `c0 + c1 T1 + c2 T2` has its stationary point at `x = -c1 / (4 c2)`.
/// With `c1 = 1 - 2^-52` and `|c2| = 1/4` that point is `-1 + 2^-52`, next to `a`.
fn near_left_series(sign: f64) -> [f64; 3] {
    [sign, sign * (1.0 - f64::EPSILON), sign * 0.25]
}

/// The stationary point as the public API gives it: the root of the derivative series.
fn stationary_point(interval: Interval<f64>, coeffs: &[f64; 3]) -> f64 {
    let mut deriv = [0.0; 3];
    derivative(interval, coeffs, &mut deriv).unwrap();
    let mut out = [0.0; 1];
    let mut work = [0.0; 3];
    assert_eq!(
        roots(interval, &deriv[..2], &mut out, &mut work).unwrap(),
        1
    );
    out[0]
}

#[test]
fn minimum_on_tie_takes_stationary_point_below_a() {
    // Given a quadratic whose minimum is a stationary point that `from_unit` puts below `a`,
    let interval = Interval::new(A, B).unwrap();
    let coeffs = near_left_series(1.0);
    let t = stationary_point(interval, &coeffs);
    assert!(
        t < A,
        "the setup needs a stationary point below a, got {t:?}"
    );
    let at_t = eval_series_on(interval, &coeffs, t).unwrap();
    let at_a = eval_series_on(interval, &coeffs, A).unwrap();
    assert!(at_t <= at_a, "the setup needs f(t) <= f(a)");
    // when the extrema are found,
    let mut work = [0.0; 16];
    let r = series_extrema(interval, &coeffs, &mut work).unwrap();
    // then the minimum is at the stationary point (a tie with f(a) goes to the smaller t),
    assert_eq!(r[0].to_bits(), t.to_bits());
    assert_eq!(r[1].to_bits(), at_t.to_bits());
    // and the maximum is at b.
    assert_eq!(r[2].to_bits(), B.to_bits());
    let at_b = eval_series_on(interval, &coeffs, B).unwrap();
    assert_eq!(r[3].to_bits(), at_b.to_bits());
}

#[test]
fn maximum_on_tie_takes_stationary_point_below_a() {
    // Given the negated quadratic, whose maximum is the stationary point below `a`,
    let interval = Interval::new(A, B).unwrap();
    let coeffs = near_left_series(-1.0);
    let t = stationary_point(interval, &coeffs);
    assert!(
        t < A,
        "the setup needs a stationary point below a, got {t:?}"
    );
    let at_t = eval_series_on(interval, &coeffs, t).unwrap();
    let at_a = eval_series_on(interval, &coeffs, A).unwrap();
    assert!(at_t >= at_a, "the setup needs f(t) >= f(a)");
    // when the extrema are found,
    let mut work = [0.0; 16];
    let r = series_extrema(interval, &coeffs, &mut work).unwrap();
    // then the maximum is at the stationary point and the minimum is at b.
    assert_eq!(r[2].to_bits(), t.to_bits());
    assert_eq!(r[3].to_bits(), at_t.to_bits());
    assert_eq!(r[0].to_bits(), B.to_bits());
    let at_b = eval_series_on(interval, &coeffs, B).unwrap();
    assert_eq!(r[1].to_bits(), at_b.to_bits());
}
