//! Given `std_dev` values, when each `_u` function runs, then the variances match the direct sum of
//! squares of the kernel, the values keep their bits, and invalid input is an error.

use ricemath_cheb::uncertainty::{
    amplitude_phase, coeffs_to_values_u, eval_series_u, values_to_coeffs_u,
};
use ricemath_cheb::{Error, coeffs_to_values, eval_series, values_to_coeffs};

const N: usize = 9;

fn data() -> ([f64; N], [f64; N]) {
    let mut v = [0.0; N];
    let mut s = [0.0; N];
    for i in 0..N {
        v[i] = f64::from(u8::try_from((i * 7 + 3) % 11).unwrap_or(0)) / 5.0 - 1.0;
        s[i] = 0.01 * f64::from(u8::try_from(i).unwrap_or(0) + 1);
    }
    (v, s)
}

/// Direct sum of squares: the kernel column j is the response to the unit vector `e_j`.
fn direct(f: fn(&[f64], &mut [f64]) -> Result<(), Error>, s: &[f64]) -> [f64; N] {
    let mut var = [0.0; N];
    for j in 0..N {
        let mut e = [0.0; N];
        e[j] = 1.0;
        let mut col = [0.0; N];
        f(&e, &mut col).unwrap();
        for k in 0..N {
            var[k] += (col[k] * s[j]) * (col[k] * s[j]);
        }
    }
    var
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * (1.0 + b.abs())
}

#[test]
fn variances_match_direct_sum_and_values_keep_bits() {
    let (v, s) = data();
    let (mut c, mut cs, mut c0) = ([0.0; N], [0.0; N], [0.0; N]);
    values_to_coeffs_u(&v, &s, &mut c, &mut cs).unwrap();
    values_to_coeffs(&v, &mut c0).unwrap();
    let want = direct(values_to_coeffs::<f64>, &s);
    for k in 0..N {
        assert_eq!(c[k].to_bits(), c0[k].to_bits());
        assert!(close(cs[k], want[k].sqrt()), "k={k}");
    }
    let (mut y, mut ys, mut y0) = ([0.0; N], [0.0; N], [0.0; N]);
    coeffs_to_values_u(&v, &s, &mut y, &mut ys).unwrap();
    coeffs_to_values(&v, &mut y0).unwrap();
    let want = direct(coeffs_to_values::<f64>, &s);
    for k in 0..N {
        assert_eq!(y[k].to_bits(), y0[k].to_bits());
        assert!(close(ys[k], want[k].sqrt()), "k={k}");
    }
    // one value for all samples equals a list of equal values
    let (mut a, mut b) = ([0.0; N], [0.0; N]);
    values_to_coeffs_u(&v, &[0.02], &mut c, &mut a).unwrap();
    values_to_coeffs_u(&v, &[0.02; N], &mut c, &mut b).unwrap();
    assert_eq!(a, b);
}

#[test]
fn eval_series_variance_matches_direct_sum() {
    let (v, s) = data();
    for x in [-1.0, -0.3, 0.0, 0.77, 1.0] {
        let (val, sd) = eval_series_u(&v, &s, x).unwrap();
        assert_eq!(val.to_bits(), eval_series(&v, x).unwrap().to_bits());
        let mut var = 0.0;
        for k in 0..N {
            let mut e = [0.0; N];
            e[k] = 1.0;
            let t = eval_series(&e, x).unwrap() * s[k];
            var += t * t;
        }
        assert!(close(sd, var.sqrt()), "x={x}");
    }
}

#[test]
fn invalid_std_dev_names_std_dev() {
    let (v, _) = data();
    let (mut o, mut os) = ([0.0; N], [0.0; N]);
    let bad: [&[f64]; 7] = [
        &[-1.0],
        &[f64::NAN],
        &[f64::INFINITY],
        &[f64::NEG_INFINITY],
        &[],
        &[0.1, 0.2],
        &[0.0, 0.0, 0.0, 0.0, -0.1, 0.0, 0.0, 0.0, 0.0],
    ];
    for b in bad {
        let e = values_to_coeffs_u(&v, b, &mut o, &mut os).unwrap_err();
        assert!(e.to_string().contains("std_dev"), "{e}");
        let e = coeffs_to_values_u(&v, b, &mut o, &mut os).unwrap_err();
        assert!(e.to_string().contains("std_dev"), "{e}");
        let e = eval_series_u(&v, b, 0.5).unwrap_err();
        assert!(e.to_string().contains("std_dev"), "{e}");
    }
}

#[test]
fn zero_std_dev_gives_zero_uncertainty() {
    let (v, _) = data();
    let (mut o, mut os) = ([1.0; N], [1.0; N]);
    values_to_coeffs_u(&v, &[0.0], &mut o, &mut os).unwrap();
    assert_eq!(os, [0.0; N]);
    coeffs_to_values_u(&v, &[0.0; N], &mut o, &mut os).unwrap();
    assert_eq!(os, [0.0; N]);
    assert_eq!(eval_series_u(&v, &[0.0], 0.3).unwrap().1, 0.0);
}

#[test]
fn amplitude_phase_flags_zero_within_uncertainty() {
    let (a, astd, p, pstd) = amplitude_phase(0.0_f64, 0.1, 2.0, 0.1).unwrap();
    assert_eq!(a, 2.0);
    assert!((p - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!(astd > 0.0 && pstd > 0.0);
    let (_, _, p, _) = amplitude_phase(-1.0_f64, 0.0, -0.0, 0.0).unwrap();
    assert!((p.abs() - core::f64::consts::PI).abs() < 1e-12);
    for (re, im) in [(0.0, 0.0), (0.1, 0.1), (0.5, 0.0)] {
        let e = amplitude_phase(re, 0.5, im, 0.5).unwrap_err();
        assert!(e.to_string().contains("amplitude"), "{e}");
    }
    assert!(amplitude_phase(0.0, 0.0, 0.0, 0.0).is_err());
    let e = amplitude_phase(1.0, -1.0, 1.0, 0.0).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
}
