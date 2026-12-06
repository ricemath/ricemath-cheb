//! Observable boundaries for the third mutation row.
use ricemath_cheb::{
    Error, Interval, MAX_ORDER, algebra::series_to_monomial, chebyshev_points_first,
    chebyshev_points_second, construct::series_quotient, roots::series_extrema,
    values_first_to_coeffs, values_to_coeffs,
};

#[test]
fn monomial_workspace_is_checked_before_writes() {
    // Given T_2 and short work, when converted, then report six required slots.
    let mut out = [9.0_f64; 3];
    let mut work = [7.0; 5];
    assert_eq!(
        series_to_monomial(&[0.0, 0.0, 1.0], &mut out, &mut work),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 6,
            found: 5
        })
    );
    assert_eq!(out, [9.0; 3]);
    assert_eq!(work, [7.0; 5]);
}

#[test]
fn quotient_checks_workspace_and_overflow() {
    // Given three output slots and short work, when sampled, then require six slots.
    for found in [3, 5] {
        let mut out = [9.0_f64; 3];
        let mut work = [7.0; 5];
        assert_eq!(
            series_quotient(&[1.0], &[1.0], &mut out, &mut work[..found]),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 6,
                found
            })
        );
        assert_eq!(out, [9.0; 3]);
        assert_eq!(work, [7.0; 5]);
    }
    // Given a nonzero divisor and overflow, when divided, then the error names b.
    let mut out = [9.0_f64];
    assert_eq!(
        series_quotient(&[f64::MAX], &[0.5], &mut out, &mut [0.0; 2]),
        Err(Error::InvalidInput {
            name: "b",
            reason: "b is zero or the quotient is not finite"
        })
    );
    assert_eq!(out, [9.0]);
}

#[test]
fn odd_node_centres_have_positive_zero_bits() {
    // Given odd node sets, when generated, then their centre is positive zero.
    let mut first = [1.0_f64; 3];
    let mut second = [1.0_f64; 3];
    chebyshev_points_first(&mut first).unwrap();
    chebyshev_points_second(&mut second).unwrap();
    assert_eq!(first[1].to_bits(), 0);
    assert_eq!(second[1].to_bits(), 0);
    let mut first = [1.0_f32; 3];
    let mut second = [1.0_f32; 3];
    chebyshev_points_first(&mut first).unwrap();
    chebyshev_points_second(&mut second).unwrap();
    assert_eq!(first[1].to_bits(), 0);
    assert_eq!(second[1].to_bits(), 0);
}

#[test]
fn extrema_degree_and_scale_boundaries() {
    // Given the maximum degree, when work is absent, then accept the degree first.
    let mut coeffs = vec![0.0_f64; MAX_ORDER + 1];
    *coeffs.last_mut().unwrap() = 1.0;
    assert_eq!(
        series_extrema(Interval::unit(), &coeffs, &mut []),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 66305,
            found: 0
        })
    );
    // Given a small multiple of T_2, when searched, then its minimum is at zero.
    assert_eq!(
        series_extrema(Interval::unit(), &[0.0, 0.0, f64::EPSILON], &mut [0.0; 11]),
        Ok([0.0, -f64::EPSILON, -1.0, f64::EPSILON])
    );
}

#[test]
fn linear_extrema_leave_work_unchanged() {
    // Given a line, when extrema use only the ends, then work is unchanged.
    let mut work = [7.0_f64; 5];
    assert_eq!(
        series_extrema(Interval::unit(), &[0.0, 1.0], &mut work),
        Ok([-1.0, -1.0, 1.0, 1.0])
    );
    assert_eq!(work, [7.0; 5]);
}

#[test]
fn extrema_keep_the_first_signed_zero_coordinate() {
    // Given a stationary left end at -0, when searched, then keep its original bits.
    let half = f64::MIN_POSITIVE;
    let interval = Interval::new(-0.0_f64, 2.0 * half).unwrap();
    let slope = f64::from_bits((2.0 * half).to_bits() - 1);
    for sign in [-1.0, 1.0] {
        // The stationary unit coordinate is -1 + 2^-53.
        // The affine map rounds this interior coordinate to positive zero.
        let coeffs = [0.0, slope * sign, 0.5 * half * sign];
        let result = series_extrema(interval, &coeffs, &mut [0.0; 11]).unwrap();
        let index = if sign > 0.0 { 0 } else { 2 };
        assert_eq!(result[index].to_bits(), (-0.0_f64).to_bits());
    }
}

#[test]
fn transforms_keep_exact_zero_modes() {
    // Given a centre impulse, when transformed, then the constant mode is exact.
    // This sample set gives c_0 = 1/2 by the interpolation definition.
    let mut second = [0.0_f64; 3];
    values_to_coeffs(&[0.0, 1.0, 0.0], &mut second).unwrap();
    assert_eq!(second[0].to_bits(), 0.5_f64.to_bits());
    assert!(second[1].abs() < f64::EPSILON);
    let mut first = [0.0_f64; 2];
    values_first_to_coeffs(&[1.0, 0.0], &mut first).unwrap();
    // T_1 at the first of two nodes is -sqrt(1/2).
    assert_eq!(first[1].to_bits(), (-libm::sqrt(0.5)).to_bits());
}
