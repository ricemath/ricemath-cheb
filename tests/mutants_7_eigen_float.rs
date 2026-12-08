//! Boundary tests next to the mutation sites of `eigen`, `float` and `roots`.
//!
//! The 13 mutants that the earlier tests did not catch are equivalent (see
//! `docs/mutants/7-eigen-float.md`). These tests keep the visible behaviour at those
//! sites fixed: the bits of a linear root, and exact eigenvalues after power-of-two scaling.

use ricemath_cheb::{hessenberg_eigenvalues, roots, Interval};

/// Next value of a fixed 64-bit linear congruential sequence (Knuth MMIX constants).
fn next(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 11
}

/// A value in `[0, 1)` with 53 random bits.
fn unit(s: &mut u64) -> f64 {
    let top = u32::try_from(next(s) >> 21).unwrap_or_default();
    let low = u32::try_from(next(s) >> 32).unwrap_or_default() >> 11;
    (f64::from(top) * 2_097_152.0 + f64::from(low)) / 9_007_199_254_740_992.0
}

#[test]
fn linear_root_is_the_correctly_rounded_quotient() {
    // For `a + b x` the root is `-a / b`; IEEE division rounds it correctly, so the
    // result bits must equal the bits of the quotient (site: roots.rs `d > 1`).
    let mut s = 0x1234_5678_9abc_def0_u64;
    for _ in 0..20_000 {
        let a = unit(&mut s) * 2.0 - 1.0;
        let b = 1.0 + unit(&mut s) * 7.0;
        let mut out = [0.0_f64; 1];
        let mut work = [0.0_f64; 3];
        let count = roots(Interval::unit(), &[a, b], &mut out, &mut work).unwrap();
        assert_eq!(count, 1);
        assert_eq!(out[0].to_bits(), (-a / b).to_bits(), "a={a:e} b={b:e}");
    }
}

#[test]
fn linear_root_f32_and_signed_zero() {
    let mut out = [1.0_f32; 1];
    let mut work = [0.0_f32; 3];
    let count = roots(Interval::unit(), &[0.0_f32, 3.0], &mut out, &mut work).unwrap();
    assert_eq!(count, 1);
    // The map from the unit interval adds the midpoint, so a zero root comes out as zero.
    assert_eq!(out[0], 0.0);
    let count = roots(Interval::unit(), &[1.0_f32, 3.0], &mut out, &mut work).unwrap();
    assert_eq!(count, 1);
    assert_eq!(out[0].to_bits(), (-1.0_f32 / 3.0).to_bits());
}

fn diagonal_eigenvalues(d0: f64, d1: f64) -> [f64; 2] {
    let mut h = [d0, 0.0, 0.0, d1];
    let (mut re, mut im) = ([0.0; 2], [0.0; 2]);
    hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
    assert_eq!(im, [0.0, 0.0]);
    re.sort_by(f64::total_cmp);
    re
}

#[test]
fn scaling_by_powers_of_two_is_exact_at_the_ends_of_the_range() {
    // Triangular input: the eigenvalues are the diagonal, and scaling by powers of two
    // does not round (sites: eigen.rs scale_to_unit loops and their guards).
    let tiny = f64::from_bits(1); // smallest subnormal, 2^-1074
    assert_eq!(diagonal_eigenvalues(tiny, 3.0 * tiny), [tiny, 3.0 * tiny]);
    let big = f64::MAX;
    assert_eq!(diagonal_eigenvalues(-big, big), [-big, big]);
    // max_abs exactly 2 and exactly 1: the boundaries of the two scaling loops.
    assert_eq!(diagonal_eigenvalues(2.0, 0.5), [0.5, 2.0]);
    assert_eq!(diagonal_eigenvalues(1.0, -0.75), [-0.75, 1.0]);
}
