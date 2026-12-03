//! Boundary checks for the public root search.

use ricemath_cheb::{Error, Float, Interval, MAX_ORDER, roots};

#[test]
fn maximum_degree_reaches_output_check() {
    // Given degree MAX_ORDER, when output is empty, then the degree is accepted.
    let mut coeffs = [0.0_f64; MAX_ORDER + 1];
    if let Some(last) = coeffs.last_mut() {
        *last = 1.0;
    }
    assert_eq!(
        roots(Interval::unit(), &coeffs, &mut [], &mut []),
        Err(Error::SliceTooShort {
            name: "out",
            needed: MAX_ORDER,
            found: 0,
        })
    );
}

fn linear_boundaries<T: Float>() {
    let tau = T::from_usize(8) * T::EPSILON.sqrt();
    let mut out = [T::from_usize(7); 2];
    let mut work = [T::ZERO; 3];
    // Given p(x) = 1/2 + 2x, when solved, then its root is -1/4.
    assert_eq!(
        roots(Interval::unit(), &[T::HALF, T::TWO], &mut out, &mut work),
        Ok(1)
    );
    assert_eq!(out[0], -T::from_f64(0.25));
    for sign in [-T::ONE, T::ONE] {
        // Given a root at the acceptance limit, then it is kept and clamped.
        let edge = sign * (T::ONE + tau);
        assert_eq!(
            roots(Interval::unit(), &[-edge, T::ONE], &mut out, &mut work),
            Ok(1)
        );
        assert_eq!(out[0], sign);
        // Given a root beyond that limit, then the output is not written.
        out.fill(T::from_usize(7));
        let outside = sign * (T::ONE + tau + T::EPSILON);
        assert_eq!(
            roots(Interval::unit(), &[-outside, T::ONE], &mut out, &mut work),
            Ok(0)
        );
        assert_eq!(out, [T::from_usize(7); 2]);
    }
}

#[test]
fn linear_roots_at_tolerance_and_beyond() {
    linear_boundaries::<f64>();
    linear_boundaries::<f32>();
}

#[test]
fn cubic_roots_are_polished_before_mapping() {
    // Given (x+3/4)(x-1/4)(x-1/2), when solved, then dyadic roots map exactly.
    let mut out = [9.0_f64; 4];
    let mut work = [0.0; 15];
    assert_eq!(
        roots(
            Interval::unit(),
            &[3.0 / 32.0, 5.0 / 16.0, 0.0, 0.25],
            &mut out,
            &mut work
        ),
        Ok(3)
    );
    assert_eq!(out, [-0.75, 0.25, 0.5, 9.0]);
    let interval = Interval::new(2.0, 6.0);
    let Ok(interval) = interval else {
        assert!(interval.is_ok());
        return;
    };
    assert_eq!(
        roots(
            interval,
            &[3.0 / 32.0, 5.0 / 16.0, 0.0, 0.25],
            &mut out,
            &mut work
        ),
        Ok(3)
    );
    assert_eq!(out, [2.5, 4.5, 5.0, 9.0]);
}
