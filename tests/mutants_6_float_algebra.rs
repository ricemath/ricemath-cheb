//! Boundary tests for the places in `f64_to_f32` (src/float.rs) and `series_to_monomial`
//! (src/algebra.rs) that cargo-mutants reported as not caught.
//!
//! All five of those mutants are equivalent; see `docs/mutants/6-float-algebra.md`.
//! These tests pin the values at the bit boundaries that make them equivalent, so that a
//! later change that makes the bit fields overlap is seen.

use ricemath_cheb::Float;
use ricemath_cheb::algebra::series_to_monomial;

/// The reference is the IEEE 754 round-to-nearest conversion of the language (`as f32`).
fn check_finite(v: f64) {
    let got = <f32 as Float>::from_f64(v);
    assert_eq!(got.to_bits(), (v as f32).to_bits(), "value {v:e}");
}

#[test]
fn sign_bit_with_largest_magnitudes() {
    // The sign is bit 31; the largest finite and the overflow magnitudes use bits 0 to 30.
    for v in [
        -f64::from(f32::MAX),
        f64::from(f32::MAX),
        -f64::MAX,
        f64::MAX,
        f64::NEG_INFINITY,
        f64::INFINITY,
        // Rounds up across the binade into f32::MAX's exponent and then to infinity.
        -(f64::from(f32::MAX) * (1.0 + f64::EPSILON)),
        -(2.0_f64.powi(128)),
        -(2.0_f64.powi(128) - 2.0_f64.powi(103)),
    ] {
        check_finite(v);
    }
}

#[test]
fn significand_with_all_fraction_bits_set() {
    // A fraction of all ones next to the hidden bit 52, in normal and subnormal ranges.
    for exponent in [-149, -140, -127, -126, 0, 1, 126, 127] {
        let all_ones = (2.0 - f64::EPSILON) * 2.0_f64.powi(exponent);
        check_finite(all_ones);
        check_finite(-all_ones);
    }
}

#[test]
fn nan_with_full_payload_keeps_sign_and_quiet_bit() {
    for sign in [0_u64, 1 << 63] {
        // Exponent all ones; the fraction bits that reach binary32 are all set.
        let v = f64::from_bits(sign | 0x7fff_ffff_ffff_ffff);
        let got = <f32 as Float>::from_f64(v).to_bits();
        assert_eq!(got, (u32::from(sign != 0) << 31) | 0x7fff_ffff);
    }
}

#[test]
fn monomial_of_short_series() {
    let mut work = [0.0_f64; 8];
    // T0 = 1, n = 1: the shifted row has only the leading zero.
    let mut out1 = [0.0_f64; 1];
    series_to_monomial(&[3.0], &mut out1, &mut work).unwrap();
    assert_eq!(out1, [3.0]);
    // T1 = x.
    let mut out2 = [0.0_f64; 2];
    series_to_monomial(&[0.0, 1.0], &mut out2, &mut work).unwrap();
    assert_eq!(out2, [0.0, 1.0]);
    // T3 = 4 x^3 - 3 x; the top power fills the last slot.
    let mut out4 = [0.0_f64; 4];
    series_to_monomial(&[0.0, 0.0, 0.0, 1.0], &mut out4, &mut work).unwrap();
    assert_eq!(out4, [0.0, -3.0, 0.0, 4.0]);
}
