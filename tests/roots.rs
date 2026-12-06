//! Replay real roots against the oracle fixtures for both float types.

mod common;

use ricemath_cheb::roots::roots;

#[test]
fn roots_replay_f64() {
    assert_eq!(common::planned::replay_roots::<f64, _>(roots), 15);
}

#[test]
fn roots_replay_f32() {
    assert_eq!(common::planned::replay_roots::<f32, _>(roots), 15);
}

use ricemath_cheb::{Error, Float, Interval, MAX_LEN, MAX_ORDER};

fn check_edges<T: Float>() {
    let iv = Interval::<T>::unit();
    let mut out = [T::from_usize(7); 3];
    let mut work = [T::ZERO; 8];
    assert_eq!(roots(iv, &[T::ONE], &mut [], &mut []), Ok(0));

    // Given a tail at the strict trim threshold, it does not increase the degree.
    let c = [T::HALF, T::ONE, T::EPSILON];
    assert_eq!(roots(iv, &c, &mut out, &mut work[..3]), Ok(1));
    assert_eq!(out[0], -T::HALF);
    assert_eq!(out[1], T::from_usize(7));

    // Given equal subnormal coefficients, their common scale cancels in the matrix.
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    let c = [T::ZERO, tiny, tiny];
    assert_eq!(roots(iv, &c, &mut out, &mut work), Ok(2));
    assert!((out[0] + T::ONE).abs() <= T::from_usize(16) * T::EPSILON);
    assert!((out[1] - T::HALF).abs() <= T::from_usize(16) * T::EPSILON);

    // Given large coefficients, matrix division must not overflow at 2*c_d.
    let c = [T::ZERO, T::MAX, T::MAX];
    assert_eq!(roots(iv, &c, &mut out, &mut work), Ok(2));
    assert!((out[0] + T::ONE).abs() <= T::from_usize(16) * T::EPSILON);
    assert!((out[1] - T::HALF).abs() <= T::from_usize(16) * T::EPSILON);

    // Given an outside linear root, no output entry is written.
    out.fill(T::from_usize(7));
    assert_eq!(roots(iv, &[T::TWO, T::ONE], &mut out, &mut work), Ok(0));
    assert_eq!(out, [T::from_usize(7); 3]);
}

#[test]
fn roots_trim_and_scale_edges() {
    check_edges::<f32>();
    check_edges::<f64>();
}

#[test]
fn roots_check_errors_in_contract_order() {
    let iv = Interval::<f64>::unit();
    assert_eq!(
        roots(iv, &[], &mut [], &mut []),
        Err(Error::EmptySlice { name: "coeffs" })
    );
    assert!(matches!(
        roots(iv, &[f64::INFINITY], &mut [], &mut []),
        Err(Error::InvalidInput { name: "coeffs", .. })
    ));
    assert!(matches!(
        roots(iv, &[0.0, -0.0], &mut [], &mut []),
        Err(Error::InvalidInput { name: "coeffs", .. })
    ));
    let mut c = vec![0.0; MAX_LEN + 1];
    assert_eq!(
        roots(iv, &c, &mut [], &mut []),
        Err(Error::TooLarge {
            name: "coeffs",
            value: MAX_LEN + 1,
            max: MAX_LEN
        })
    );
    c.truncate(MAX_ORDER + 2);
    c[MAX_ORDER + 1] = 1.0;
    assert_eq!(
        roots(iv, &c, &mut [], &mut []),
        Err(Error::TooLarge {
            name: "coeffs",
            value: MAX_ORDER + 1,
            max: MAX_ORDER
        })
    );
    assert_eq!(
        roots(iv, &[0.0, 1.0], &mut [], &mut []),
        Err(Error::SliceTooShort {
            name: "out",
            needed: 1,
            found: 0
        })
    );
    assert_eq!(
        roots(iv, &[0.0, 1.0], &mut [0.0], &mut [0.0; 2]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 3,
            found: 2
        })
    );
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}
