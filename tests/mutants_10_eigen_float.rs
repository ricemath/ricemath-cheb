//! Visible-behaviour tests at the mutation sites of eigen, float, algebra, construct and roots.
//! Reference values are exact: Chebyshev integer coefficients and exact powers of two.

use ricemath_cheb::algebra::series_to_monomial;
use ricemath_cheb::{Interval, hessenberg_eigenvalues, roots};

#[test]
fn monomial_coefficients_of_t2_t3_t4_are_exact() {
    let cases: [(&[f64], &[f64]); 3] = [
        (&[0.0, 0.0, 1.0], &[-1.0, 0.0, 2.0]),
        (&[0.0, 0.0, 0.0, 1.0], &[0.0, -3.0, 0.0, 4.0]),
        (&[0.0, 0.0, 0.0, 0.0, 1.0], &[1.0, 0.0, -8.0, 0.0, 8.0]),
    ];
    for (c, want) in cases {
        let mut out = vec![f64::NAN; c.len()];
        let mut work = vec![0.0; 2 * c.len()];
        series_to_monomial(c, &mut out, &mut work).unwrap();
        assert_eq!(out, want);
    }
}

#[test]
fn roots_of_t3_are_sorted_and_symmetric() {
    let mut out = [f64::NAN; 3];
    let mut work = [0.0; 15];
    let n = roots(
        Interval::new(-1.0, 1.0).unwrap(),
        &[0.0, 0.0, 0.0, 1.0],
        &mut out,
        &mut work,
    )
    .unwrap();
    assert_eq!(n, 3);
    assert!(out[0] < out[1] && out[1] < out[2], "{out:?}");
    let r = 0.75_f64.sqrt();
    assert!((out[0] + r).abs() < 1e-14 && out[1].abs() < 1e-14 && (out[2] - r).abs() < 1e-14);
}

#[test]
fn eigenvalues_of_a_diagonal_matrix_scale_exactly() {
    for e in [-1070, -3, 0, 3, 1020] {
        let s = 2.0_f64.powi(e);
        let mut h = [3.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0].map(|v| v * s);
        let (mut re, mut im) = ([0.0; 3], [0.0; 3]);
        hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im).unwrap();
        let mut got = re;
        got.sort_by(f64::total_cmp);
        assert_eq!(got, [s, 2.0 * s, 3.0 * s], "e = {e}");
        assert_eq!(im, [0.0; 3]);
    }
}
