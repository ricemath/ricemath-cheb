//! Replay and identity tests for calculus on a Chebyshev series.
mod common;

use ricemath_cheb::calculus::{definite_integral, derivative, integral};
use ricemath_cheb::{Float, Interval};

fn replay<T: Float>() {
    assert_eq!(common::planned::replay_derivative::<T, _>(derivative), 36);
    assert_eq!(common::planned::replay_integral::<T, _>(integral), 36);
    assert_eq!(common::planned::replay_definite::<T, _>(definite_integral), 36);
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn integral_identities() {
    // Given a series on [0, 4], when it is integrated and differentiated,
    // then its coefficients return and the integral at b is the definite integral.
    let iv = Interval::new(0.0_f64, 4.0).unwrap();
    let coeffs = [0.5, -0.25, 0.125, 1.0, -0.75];
    let mut antiderivative = [0.0; 6];
    let mut recovered = [0.0; 6];
    integral(iv, &coeffs, &mut antiderivative).unwrap();
    derivative(iv, &antiderivative, &mut recovered).unwrap();
    let bound = 64.0 * f64::EPSILON * 4.0;
    for (&actual, expected) in recovered.iter().zip(coeffs.into_iter().chain([0.0])) {
        assert!((actual - expected).abs() <= bound);
    }
    let at_b = ricemath_cheb::clenshaw::eval_series_on(iv, &antiderivative, 4.0).unwrap();
    assert!((definite_integral(iv, &coeffs).unwrap() - at_b).abs() <= bound);
    let at_a = ricemath_cheb::clenshaw::eval_series_on(iv, &antiderivative, 0.0).unwrap();
    assert!(at_a.abs() <= bound);
}
