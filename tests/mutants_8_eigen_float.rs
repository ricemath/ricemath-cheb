//! Boundary tests at the sites of the mutation list for eigen, float, algebra, construct and roots.
//!
//! The reference values come from exact mathematics: integer coefficients of the Chebyshev
//! polynomials, IEEE 754 rounding of the exact decimal value, and exact powers of two.

use ricemath_cheb::algebra::series_to_monomial;
use ricemath_cheb::construct::series_quotient;
use ricemath_cheb::{Error, Float, Interval, hessenberg_eigenvalues, roots};

fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn binomial(n: i64, k: i64) -> i64 {
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}

/// Coefficient of `x^(k - 2m)` in `T_k`: `(-1)^m 2^(k-2m-1) k / (k-m) C(k-m, m)` for `k > 0`.
fn chebyshev_monomial(k: usize) -> Vec<f64> {
    let mut out = vec![0.0; k + 1];
    if k == 0 {
        out[0] = 1.0;
        return out;
    }
    let ki = i64::try_from(k).unwrap();
    for m in 0..=ki / 2 {
        let power = ki - 2 * m;
        let magnitude = if power == 0 {
            // 2^(-1) * k / (k - m) * C(k - m, m) is an integer for k = 2m.
            ki * binomial(ki - m, m) / (2 * (ki - m))
        } else {
            (1_i64 << (power - 1)) * ki * binomial(ki - m, m) / (ki - m)
        };
        let sign = if m % 2 == 0 { 1 } else { -1 };
        out[usize::try_from(power).unwrap()] = f64::from(i32::try_from(sign * magnitude).unwrap());
    }
    out
}

#[test]
fn each_chebyshev_basis_vector_gives_exact_integer_powers() {
    for n in 1..=12 {
        for k in 0..n {
            let mut coeffs = vec![0.0; n];
            coeffs[k] = 1.0;
            let mut out = vec![f64::NAN; n];
            // Two sentinel slots after `2n` must stay unchanged.
            let mut work = vec![7.5; 2 * n + 2];
            series_to_monomial(&coeffs, &mut out, &mut work).unwrap();
            let mut want = chebyshev_monomial(k);
            want.resize(n, 0.0);
            assert_eq!(out, want, "n = {n}, k = {k}");
            assert_eq!(&work[2 * n..], &[7.5, 7.5], "n = {n}, k = {k}");
        }
    }
}

#[test]
fn monomial_work_one_short_is_an_error_and_changes_nothing() {
    let coeffs = [1.0, 2.0, 3.0];
    let mut out = [9.0; 3];
    let mut work = [4.0; 5];
    let err = series_to_monomial(&coeffs, &mut out, &mut work).unwrap_err();
    assert_eq!(
        err,
        Error::SliceTooShort {
            name: "work",
            needed: 6,
            found: 5
        }
    );
    assert_eq!(out, [9.0; 3]);
    assert_eq!(work, [4.0; 5]);
}

#[test]
fn quotient_work_at_and_below_the_limit() {
    for n in 1..=6 {
        for len in [n / 2, n, 2 * n - 1] {
            let mut coeffs = vec![3.0_f64; n];
            let mut work = vec![5.0_f64; len];
            let err = series_quotient(&[2.0], &[1.0], &mut coeffs, &mut work).unwrap_err();
            assert_eq!(
                err,
                Error::SliceTooShort {
                    name: "work",
                    needed: 2 * n,
                    found: len
                },
                "n = {n}, len = {len}"
            );
            assert!(coeffs.iter().all(|c| c.to_bits() == 3.0_f64.to_bits()));
            assert!(work.iter().all(|w| w.to_bits() == 5.0_f64.to_bits()));
        }
        // Exactly `2n` work slots is enough: the constant 2 / 1 gives the series [2, 0, ...].
        let mut coeffs = vec![3.0_f64; n];
        let mut work = vec![5.0; 2 * n];
        series_quotient(&[2.0], &[1.0], &mut coeffs, &mut work).unwrap();
        assert!((coeffs[0] - 2.0).abs() < 1e-14, "n = {n}");
        assert!(coeffs[1..].iter().all(|c| c.abs() < 1e-14), "n = {n}");
    }
}

/// Reference: the exact decimal value of `v` (every binary64 value has at most 767 significant
/// digits), rounded to `f32` by the correctly rounded parser of the standard library.
fn ieee_f32(v: f64) -> f32 {
    format!("{v:.800e}").parse().unwrap()
}

fn to_f32(v: f64) -> f32 {
    <f32 as Float>::from_f64(v)
}

#[test]
fn f32_rounding_matches_ieee_rounding_at_the_edges() {
    let edges = [
        0.0,
        f64::from(f32::MAX),
        f64::from(f32::MAX) * (1.0 + f64::EPSILON),
        2.0_f64.powi(128) * (1.0 - 2.0_f64.powi(-25)),
        2.0_f64.powi(128),
        f64::from(f32::MIN_POSITIVE),
        f64::from(f32::MIN_POSITIVE) * (1.0 - 2.0_f64.powi(-24)),
        2.0_f64.powi(-149),
        2.0_f64.powi(-150),
        2.0_f64.powi(-150) * (1.0 + f64::EPSILON),
        2.0_f64.powi(-149) * 1.5,
        2.0_f64.powi(-149) * 2.5,
        1.0 + 2.0_f64.powi(-24),
        1.0 + 3.0 * 2.0_f64.powi(-24),
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::INFINITY,
    ];
    for v in edges {
        for s in [v, -v] {
            assert_eq!(to_f32(s).to_bits(), ieee_f32(s).to_bits(), "{s:e}");
        }
    }
}

#[test]
fn f32_rounding_matches_ieee_rounding_on_a_seeded_sweep() {
    let mut s = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..20_000 {
        let r = next(&mut s);
        // Exponent fields 860 to 1163 cover zero, subnormal, normal and overflow results.
        let exponent = 860 + (r >> 52) % 304;
        let bits =
            (r & 0x8000_0000_0000_0000) | (exponent << 52) | (next(&mut s) & 0x000f_ffff_ffff_ffff);
        let v = f64::from_bits(bits);
        assert_eq!(to_f32(v).to_bits(), ieee_f32(v).to_bits(), "{bits:#x}");
    }
}

#[test]
fn f32_nan_keeps_sign_top_payload_and_is_quiet() {
    // Quiet NaN with payload bit 29 set (bit 0 of the binary32 payload).
    let cases = [
        (0x7ff8_0000_2000_0000_u64, 0x7fc0_0001_u32),
        (0xfff8_0000_2000_0000, 0xffc0_0001),
        // Signalling NaN: the binary32 result sets the quiet bit.
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
        (0xfff0_0000_0000_0001, 0xffc0_0000),
        // Every payload bit set.
        (0xffff_ffff_ffff_ffff, 0xffff_ffff),
    ];
    for (input, want) in cases {
        assert_eq!(to_f32(f64::from_bits(input)).to_bits(), want, "{input:#x}");
    }
}

/// Eigenvalues of the companion matrix of `(x - 1)(x - 2)(x - 3)` times `2^e`.
fn companion_eigenvalues(e: i32) -> ([f64; 3], [f64; 3]) {
    let s = 2.0_f64.powi(e);
    let mut h = [6.0, -11.0, 6.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].map(|v| v * s);
    let (mut re, mut im) = ([0.0; 3], [0.0; 3]);
    hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im).unwrap();
    (re, im)
}

#[test]
fn power_of_two_scaling_gives_scaled_eigenvalue_bits() {
    let (re0, im0) = companion_eigenvalues(0);
    for (k, want) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        assert!((re0[k] - want).abs() < 1e-10, "{re0:?}");
        assert_eq!(im0[k], 0.0);
    }
    for e in [-1000, -500, -3, -1, 1, 2, 500, 1000] {
        let (re, im) = companion_eigenvalues(e);
        let s = 2.0_f64.powi(e);
        for k in 0..3 {
            assert_eq!(re[k].to_bits(), (re0[k] * s).to_bits(), "e = {e}");
            assert_eq!(im[k].to_bits(), (im0[k] * s).to_bits(), "e = {e}");
        }
    }
}

#[test]
fn rotation_block_has_exact_imaginary_pair() {
    // [[0, -1], [1, 0]] has eigenvalues +-i; a power of two scale keeps them exact.
    for e in [-1060, -1, 0, 1, 1023] {
        let s = 2.0_f64.powi(e);
        let mut h = [0.0, -s, s, 0.0];
        let (mut re, mut im) = ([9.0; 2], [9.0; 2]);
        hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
        assert_eq!(re, [0.0, 0.0], "e = {e}");
        assert_eq!(im, [-s, s], "e = {e}");
    }
}

#[test]
fn non_finite_matrix_is_rejected() {
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let mut h = [1.0, bad, 1.0, 0.0];
        let (mut re, mut im) = ([0.0; 2], [0.0; 2]);
        let err = hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap_err();
        assert!(matches!(err, Error::InvalidInput { .. }), "{err:?}");
    }
}

fn linear_roots(c0: f64, c1: f64) -> (usize, f64) {
    let mut out = [f64::NAN; 1];
    let mut work = [0.0; 3];
    let count = roots(
        Interval::new(-1.0, 1.0).unwrap(),
        &[c0, c1],
        &mut out,
        &mut work,
    )
    .unwrap();
    (count, out[0])
}

#[test]
fn linear_root_at_the_ends_and_just_outside() {
    // Root exactly at +1 and -1.
    assert_eq!(linear_roots(-3.0, 3.0), (1, 1.0));
    assert_eq!(linear_roots(3.0, 3.0), (1, -1.0));
    // Root 1 + 2^-30 is inside the tolerance 8 sqrt(eps) and is clamped to 1.
    let c0 = -(1.0 + 2.0_f64.powi(-30));
    assert_eq!(linear_roots(c0, 1.0), (1, 1.0));
    assert_eq!(linear_roots(-c0, 1.0), (1, -1.0));
    // Root 1 + 2^-20 is outside the tolerance.
    assert_eq!(linear_roots(-(1.0 + 2.0_f64.powi(-20)), 1.0).0, 0);
    // A root inside is the correctly rounded quotient.
    for (c0, c1) in [(1.0, 3.0), (-2.0, 7.0), (5.0, -11.0), (1.0, 10.0)] {
        assert_eq!(linear_roots(c0, c1), (1, -c0 / c1), "{c0} {c1}");
    }
}
