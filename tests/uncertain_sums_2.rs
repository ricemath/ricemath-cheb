//! Given independent coefficient errors, the sum forms keep values and analytic deviations.
use ricemath_cheb::uncertainty::{definite_integral_u, series_add_u};
use ricemath_cheb::{Interval, definite_integral, series_add};

#[test]
fn addition_keeps_bits_and_uses_independent_errors() {
    for (a, b) in [
        (&[1.0, -2.0][..], &[3.0][..]),
        (&[1.0][..], &[3.0, 4.0][..]),
    ] {
        let (mut value, mut plain, mut std) = ([0.0_f64; 2], [0.0_f64; 2], [0.0_f64; 2]);
        series_add_u(a, &[0.03], b, &[0.04], &mut value, &mut std).unwrap();
        series_add(a, b, &mut plain).unwrap();
        assert_eq!(value.map(f64::to_bits), plain.map(f64::to_bits));
        assert!((std[0] - 0.05).abs() < 1e-6 * 0.05);
        let expected = if a.len() == 2 { 0.03 } else { 0.04 };
        assert!((std[1] - expected).abs() < 1e-6 * expected);
    }
}

#[test]
fn integral_keeps_bits_and_uses_analytic_weights() {
    let iv = Interval::new(2.0_f64, 8.0).unwrap();
    let c = [2.0, -1.0, 3.0, 4.0, -0.5];
    let s = [0.01, 9.0, 0.03, 8.0, 0.05];
    let (value, std) = definite_integral_u(iv, &c, &s).unwrap();
    assert_eq!(
        value.to_bits(),
        definite_integral(iv, &c).unwrap().to_bits()
    );
    // Integral weights are 6, 0, -2, 0, -0.4 on this interval.
    let expected = libm::sqrt(0.06_f64.powi(2) + 0.06_f64.powi(2) + 0.02_f64.powi(2));
    assert!((std - expected).abs() < 1e-6 * expected);
    assert_eq!(definite_integral_u(iv, &c, &[0.0]).unwrap().1, 0.0);
    assert_eq!(definite_integral_u(iv, &[2.0], &[0.01]).unwrap().1, 0.06);
}

#[test]
fn invalid_deviations_and_lengths_are_errors() {
    let (mut value, mut std) = ([0.0_f64; 2], [0.0_f64; 2]);
    for bad in [
        &[-1.0][..],
        &[f64::NAN][..],
        &[f64::INFINITY][..],
        &[][..],
        &[0.1; 3][..],
    ] {
        assert!(series_add_u(&[1.0; 2], bad, &[2.0], &[0.0], &mut value, &mut std).is_err());
        assert!(series_add_u(&[1.0; 2], &[0.0], &[2.0], bad, &mut value, &mut std).is_err());
        assert!(definite_integral_u(Interval::unit(), &[1.0; 2], bad).is_err());
    }
    assert!(series_add_u(&[1.0; 2], &[0.0], &[2.0], &[0.0], &mut value, &mut []).is_err());
    assert!(definite_integral_u(Interval::unit(), &[], &[0.0]).is_err());
}

#[test]
fn f32_and_zero_deviations_work() {
    let (mut value, mut std) = ([0.0_f32; 2], [1.0_f32; 2]);
    series_add_u(&[1.0, 2.0], &[0.0], &[3.0], &[0.0], &mut value, &mut std).unwrap();
    assert_eq!(value, [4.0, 2.0]);
    assert_eq!(std, [0.0; 2]);
    let (value, std) = definite_integral_u(Interval::unit(), &[2.0_f32], &[0.0]).unwrap();
    assert_eq!(value.to_bits(), 4.0_f32.to_bits());
    assert_eq!(std, 0.0);
}

#[test]
fn scaled_norms_and_integral_weights_avoid_intermediate_overflow() {
    let (mut value, mut std) = ([0.0_f64; 1], [0.0_f64; 1]);
    for scale in [1e-300_f64, 1e300] {
        series_add_u(
            &[0.0],
            &[3.0 * scale],
            &[0.0],
            &[4.0 * scale],
            &mut value,
            &mut std,
        )
        .unwrap();
        assert!((std[0] / (5.0 * scale) - 1.0).abs() < 1e-6);
    }
    let wide = Interval::new(-f64::MAX, f64::MAX).unwrap();
    let (_, wide_std) = definite_integral_u(wide, &[0.0], &[0.25]).unwrap();
    assert_eq!(wide_std, f64::MAX * 0.5);
    let small = Interval::new(-0.125, 0.125).unwrap();
    let (_, small_std) = definite_integral_u(small, &[0.0], &[f64::MAX]).unwrap();
    assert_eq!(small_std, f64::MAX * 0.25);
    assert!(definite_integral_u(Interval::unit(), &[0.0], &[f64::MAX]).is_err());
    assert!(
        series_add_u(
            &[0.0],
            &[f64::MAX],
            &[0.0],
            &[f64::MAX],
            &mut value,
            &mut std
        )
        .is_err()
    );
}
