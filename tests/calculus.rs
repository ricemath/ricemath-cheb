//! Replay and identity tests for calculus on a Chebyshev series.
mod common;

use ricemath_cheb::calculus::{definite_integral, derivative, integral};
use ricemath_cheb::{Float, Interval};

fn replay<T: Float>() {
    assert_eq!(common::planned::replay_derivative::<T, _>(derivative), 36);
    assert_eq!(common::planned::replay_integral::<T, _>(integral), 36);
    assert_eq!(
        common::planned::replay_definite::<T, _>(definite_integral),
        36
    );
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

fn input_boundaries<T: Float>() {
    use ricemath_cheb::{Error, MAX_LEN};

    let iv = Interval::<T>::unit();
    // Given invalid coefficients and a wrong output length, when called,
    // then coefficient errors take priority and the output stays unchanged.
    for routine in [derivative::<T>, integral::<T>] {
        let mut out = [T::ONE; 3];
        for (coeffs, expected) in [
            (vec![], Error::EmptySlice { name: "coeffs" }),
            (
                vec![T::ZERO; MAX_LEN + 1],
                Error::TooLarge {
                    name: "coeffs",
                    value: MAX_LEN + 1,
                    max: MAX_LEN,
                },
            ),
        ] {
            assert_eq!(routine(iv, &coeffs, &mut out), Err(expected));
            assert_eq!(definite_integral(iv, &coeffs), Err(expected));
            assert_eq!(out, [T::ONE; 3]);
        }
        for value in [T::INFINITY, -T::INFINITY, T::from_f64(f64::NAN)] {
            assert!(matches!(
                routine(iv, &[value], &mut out),
                Err(Error::InvalidInput { name: "coeffs", .. })
            ));
            assert!(matches!(
                definite_integral(iv, &[value]),
                Err(Error::InvalidInput { name: "coeffs", .. })
            ));
            assert_eq!(out, [T::ONE; 3]);
        }
        assert!(matches!(
            routine(iv, &[T::ONE], &mut out),
            Err(Error::LengthMismatch {
                name: "out",
                found: 3,
                ..
            })
        ));
        assert_eq!(out, [T::ONE; 3]);
    }

    // Given MAX_LEN coefficients of a constant, when called, then the full
    // input length is accepted, including the integral's MAX_LEN + 1 output.
    let mut coeffs = [T::ZERO; MAX_LEN];
    coeffs[0] = T::ONE;
    let mut deriv = [T::ONE; MAX_LEN];
    derivative(iv, &coeffs, &mut deriv).unwrap();
    assert!(deriv.iter().all(|&v| v == T::ZERO));
    let mut integ = [T::ONE; MAX_LEN + 1];
    integral(iv, &coeffs, &mut integ).unwrap();
    assert_eq!(integ[0], T::ONE);
    assert_eq!(integ[1], T::ONE);
    assert!(integ[2..].iter().all(|&v| v == T::ZERO));
    assert_eq!(definite_integral(iv, &coeffs), Ok(T::TWO));
}

#[test]
fn input_boundaries_f64() {
    input_boundaries::<f64>();
}

#[test]
fn input_boundaries_f32() {
    input_boundaries::<f32>();
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}
