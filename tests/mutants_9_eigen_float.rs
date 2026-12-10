//! Visible-behaviour tests at the sites of the mutation list for eigen, float, algebra,
//! construct and roots. Reference values are exact: Chebyshev integer coefficients, exact
//! powers of two and IEEE 754 rounding of exact decimal values.

use ricemath_cheb::algebra::series_to_monomial;
use ricemath_cheb::construct::series_quotient;
use ricemath_cheb::{Error, Interval, hessenberg_eigenvalues, roots};

#[test]
fn t5_monomial_coefficients_are_exact() {
    // T_5 = 16 x^5 - 20 x^3 + 5 x
    let coeffs = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let mut out = [f64::NAN; 6];
    let mut work = [0.0; 12];
    series_to_monomial(&coeffs, &mut out, &mut work).unwrap();
    assert_eq!(out, [0.0, 5.0, 0.0, -20.0, 0.0, 16.0]);
}

#[test]
fn monomial_work_one_short_is_an_error() {
    let coeffs = [1.0, 2.0, 3.0];
    let mut out = [0.0; 3];
    let mut work = [0.0; 5];
    let r = series_to_monomial(&coeffs, &mut out, &mut work);
    assert!(matches!(r, Err(Error::SliceTooShort { .. })), "{r:?}");
}

#[test]
fn quotient_work_below_the_limit_is_an_error() {
    let (a, b) = ([1.0, 0.5, 0.25], [2.0, 0.0, 0.0]);
    for len in [0, 3, 5] {
        let mut out = [0.0; 3];
        let mut work = vec![0.0; len];
        let r = series_quotient(&a, &b, &mut out, &mut work);
        assert!(matches!(r, Err(Error::SliceTooShort { .. })), "{len} {r:?}");
    }
}

fn eig(e: i32) -> ([f64; 3], [f64; 3]) {
    let s = 2.0_f64.powi(e);
    let mut h = [6.0, -11.0, 6.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].map(|v| v * s);
    let (mut re, mut im) = ([0.0; 3], [0.0; 3]);
    hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im).unwrap();
    (re, im)
}

#[test]
fn eigenvalue_bits_scale_exactly_with_powers_of_two() {
    let (re0, im0) = eig(0);
    for (k, want) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        assert!((re0[k] - want).abs() < 1e-10);
    }
    for e in [-1060, -600, -2, -1, 1, 2, 600, 1000] {
        let (re, im) = eig(e);
        let s = 2.0_f64.powi(e);
        for k in 0..3 {
            assert_eq!(re[k].to_bits(), (re0[k] * s).to_bits(), "e = {e}");
            assert_eq!(im[k].to_bits(), (im0[k] * s).to_bits(), "e = {e}");
        }
    }
}

#[test]
fn zero_matrix_gives_zero_eigenvalues() {
    let (mut re, mut im) = ([1.0; 2], [1.0; 2]);
    let mut h = [0.0; 4];
    hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
    assert_eq!((re, im), ([0.0; 2], [0.0; 2]));
}

fn linear(c0: f64, c1: f64) -> (usize, f64) {
    let mut out = [f64::NAN; 1];
    let mut work = [0.0; 3];
    let n = roots(
        Interval::new(-1.0, 1.0).unwrap(),
        &[c0, c1],
        &mut out,
        &mut work,
    )
    .unwrap();
    (n, out[0])
}

#[test]
fn linear_roots_at_the_ends_and_the_tolerance() {
    assert_eq!(linear(-3.0, 3.0), (1, 1.0));
    assert_eq!(linear(3.0, 3.0), (1, -1.0));
    assert_eq!(linear(-(1.0 + 2.0_f64.powi(-30)), 1.0), (1, 1.0));
    assert_eq!(linear(-(1.0 + 2.0_f64.powi(-20)), 1.0).0, 0);
    for (c0, c1) in [(1.0, 3.0), (-2.0, 7.0), (5.0, -11.0)] {
        assert_eq!(linear(c0, c1), (1, -c0 / c1));
    }
}
