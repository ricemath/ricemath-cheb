//! Boundary tests at the mutation sites of eigen, float, algebra, construct and roots.
//! Reference values are exact: powers of two, integer Chebyshev coefficients and bit patterns.

use ricemath_cheb::algebra::series_to_monomial;
use ricemath_cheb::{Interval, hessenberg_eigenvalues, roots};

#[test]
fn monomial_of_t5_is_exact() {
    let c = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let mut out = [f64::NAN; 6];
    let mut work = [0.0; 12];
    series_to_monomial(&c, &mut out, &mut work).unwrap();
    assert_eq!(out, [0.0, 5.0, 0.0, -20.0, 0.0, 16.0]);
}

#[test]
fn root_of_a_degree_one_series_is_exact_at_the_interval_edge() {
    let mut out = [f64::NAN; 1];
    let mut work = [0.0; 5];
    // c0 + c1 T1 with c0 = -c1: the root is x = 1, exactly the upper limit.
    let iv = Interval::new(-1.0, 1.0).unwrap();
    let n = roots(iv, &[-0.5, 0.5], &mut out, &mut work).unwrap();
    assert_eq!(n, 1);
    assert_eq!(out[0], 1.0);
}

#[test]
fn eigenvalues_of_extreme_scale_are_exact() {
    for e in [-1074, 1022] {
        let s = 2.0_f64.powi(e);
        let mut h = [s, 0.0, 0.0, 2.0 * s];
        let (mut re, mut im) = ([0.0; 2], [0.0; 2]);
        hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
        let mut got = re;
        got.sort_by(f64::total_cmp);
        assert_eq!(got, [s, 2.0 * s], "e = {e}");
    }
}
