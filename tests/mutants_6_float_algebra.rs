//! Boundary tests for the places in `f64_to_f32` (src/float.rs) and `series_to_monomial`
//! (src/algebra.rs) that cargo-mutants reported as not caught.
//!
//! All five of those mutants are equivalent; see `docs/mutants/6-float-algebra.md`.
//! These tests pin the values at the bit boundaries that make them equivalent, so that a
//! later change that makes the bit fields overlap is seen.

use ricemath_cheb::Float;
use ricemath_cheb::algebra::series_to_monomial;

fn check(v: f64, expected: f32) {
    let got = <f32 as Float>::from_f64(v);
    assert_eq!(got.to_bits(), expected.to_bits(), "value {v:e}");
}

/// The binary32 value `2^k` from its bits, for `-149 <= k <= 128` (`k = 128` is infinity).
fn pow2_f32(k: i32) -> f32 {
    let bits = if k >= -126 {
        u32::try_from(k + 127).unwrap() << 23
    } else {
        1_u32 << u32::try_from(k + 149).unwrap()
    };
    f32::from_bits(bits)
}

#[test]
fn sign_bit_with_largest_magnitudes() {
    // The sign is bit 31; the largest finite and the overflow magnitudes use bits 0 to 30.
    let max = f64::from(f32::MAX);
    // f32::MAX is 2^128 - 2^104, so 2^128 - 2^103 is the midpoint to 2^128; ties go to the
    // even significand, which overflows to infinity.
    let midpoint = 2.0_f64.powi(128) - 2.0_f64.powi(103);
    for (v, expected) in [
        (max, f32::MAX),
        (max * (1.0 + f64::EPSILON), f32::MAX),
        (midpoint, f32::INFINITY),
        (2.0_f64.powi(128), f32::INFINITY),
        (f64::MAX, f32::INFINITY),
        (f64::INFINITY, f32::INFINITY),
    ] {
        check(v, expected);
        check(-v, -expected);
    }
}

#[test]
fn significand_with_all_fraction_bits_set() {
    // A fraction of all ones next to the hidden bit 52 is 2^(e+1) - 2^(e-52); it is below
    // half an f32 ulp from 2^(e+1), so it rounds up, in normal and subnormal ranges.
    for exponent in [-149, -140, -127, -126, 0, 1, 126, 127] {
        let all_ones = (2.0 - f64::EPSILON) * 2.0_f64.powi(exponent);
        let expected = pow2_f32(exponent + 1);
        check(all_ones, expected);
        check(-all_ones, -expected);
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
