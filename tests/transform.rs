//! The four transforms against every row of `tests/fixtures/coeffs.tsv` and its `_f32` twin
//! (route O; route S is checked by the generator; see `tests/common/seed.rs`), and the round
//! trip (route P).

mod common;

use ricemath_cheb::transform::{
    coeffs_to_values, coeffs_to_values_first, values_first_to_coeffs, values_to_coeffs,
};

#[test]
fn values_to_coeffs_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_values_to_coeffs::<f64, _>("second", values_to_coeffs),
        32
    );
    assert_eq!(
        common::seed::replay_values_to_coeffs::<f32, _>("second", values_to_coeffs),
        32
    );
}

#[test]
fn values_first_to_coeffs_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_values_to_coeffs::<f64, _>("first", values_first_to_coeffs),
        32
    );
    assert_eq!(
        common::seed::replay_values_to_coeffs::<f32, _>("first", values_first_to_coeffs),
        32
    );
}

#[test]
fn coeffs_to_values_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_coeffs_to_values::<f64, _>("second", coeffs_to_values),
        32
    );
    assert_eq!(
        common::seed::replay_coeffs_to_values::<f32, _>("second", coeffs_to_values),
        32
    );
}

#[test]
fn coeffs_to_values_first_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_coeffs_to_values::<f64, _>("first", coeffs_to_values_first),
        32
    );
    assert_eq!(
        common::seed::replay_coeffs_to_values::<f32, _>("first", coeffs_to_values_first),
        32
    );
}

/// Route P: values to coefficients and back gives the values again, within
/// `8 * n * eps * max |v|`, for both kinds.
#[test]
fn round_trip_gives_the_values_back() {
    for n in [1_usize, 2, 3, 16, 17, 100, 257] {
        let v: Vec<f64> = (0..n)
            .map(|j| f64::from(u32::try_from((j * 37) % 17).unwrap()) / 16.0 - 0.5)
            .collect();
        let vmax = v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        let tol =
            8.0 * f64::from(u32::try_from(n).unwrap()) * f64::EPSILON * vmax.max(f64::MIN_POSITIVE);
        let mut c = vec![0.0; n];
        let mut w = vec![0.0; n];
        values_to_coeffs(&v, &mut c).unwrap();
        coeffs_to_values(&c, &mut w).unwrap();
        for j in 0..n {
            assert!(
                (w[j] - v[j]).abs() <= tol,
                "second n = {n} j = {j}: {} vs {}",
                w[j],
                v[j]
            );
        }
        values_first_to_coeffs(&v, &mut c).unwrap();
        coeffs_to_values_first(&c, &mut w).unwrap();
        for j in 0..n {
            assert!(
                (w[j] - v[j]).abs() <= tol,
                "first n = {n} j = {j}: {} vs {}",
                w[j],
                v[j]
            );
        }
    }
}

#[test]
fn shared_helpers_replay_the_core() {
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}

#[test]
fn fast_lengths_agree_with_direct() {
    use ricemath_cheb::transform::*;
    type Direct = fn(&[f64], &mut [f64]) -> Result<(), ricemath_cheb::Error>;
    type Fast = fn(&[f64], &mut [f64], &mut [f64]) -> Result<(), ricemath_cheb::Error>;
    for n in (1..=200).chain([4097]) {
        let v: Vec<f64> = (0..n)
            .map(|j| libm::sin(f64::from(u32::try_from(j).unwrap()) * 1.7))
            .collect();
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut work = vec![0.0; fast_work_len::<f64>(n).unwrap()];        let pairs: [(Direct, Fast); 4] = [
            (values_to_coeffs, values_to_coeffs_fast),
            (values_first_to_coeffs, values_first_to_coeffs_fast),
            (coeffs_to_values, coeffs_to_values_fast),
            (coeffs_to_values_first, coeffs_to_values_first_fast),
        ];
        for (direct, fast) in pairs {
            direct(&v, &mut a).unwrap();
            fast(&v, &mut b, &mut work).unwrap();
            let scale = v.iter().map(|x| x.abs()).sum::<f64>().max(1.0);
            for (x, y) in a.iter().zip(&b) {
                assert!(
                    (x - y).abs()
                        < 256.0
                            * f64::EPSILON
                            * scale
                            * (f64::from(u32::try_from(n).unwrap())).sqrt(),
                    "n={n}: {x} {y}"
                );
            }
        }
    }
}

#[test]
fn fast_fixtures_both_precisions() {
    use ricemath_cheb::{Float, transform::*};
    fn check<T: Float>() {
        for first in [false, true] {
            let (_, rows) = common::seed::coeff_rows::<T>(if first { "first" } else { "second" });
            for row in rows {
                let mut work = vec![T::ZERO; fast_work_len::<T>(row.n).unwrap()];
                for forward in [false, true] {
                    let input: Vec<T> = (if forward { &row.values } else { &row.coeffs })
                        .iter()
                        .map(|&v| T::from_f64(v))
                        .collect();
                    let mut out = vec![T::ZERO; row.n];
                    match (first, forward) {
                        (false, true) => {
                            values_to_coeffs_fast(&input, &mut out, &mut work).unwrap();
                        }
                        (true, true) => {
                            values_first_to_coeffs_fast(&input, &mut out, &mut work).unwrap();
                        }
                        (false, false) => {
                            coeffs_to_values_fast(&input, &mut out, &mut work).unwrap();
                        }
                        (true, false) => {
                            coeffs_to_values_first_fast(&input, &mut out, &mut work).unwrap();
                        }
                    }
                    let (expected, bound) = if forward {
                        (&row.coeffs, row.k_vc * row.vscale)
                    } else {
                        (&row.values, row.k_cv * row.csum)
                    };
                    for (actual, expected) in out.iter().zip(expected) {
                        assert!(
                            (actual.to_f64() - expected).abs()
                                <= bound
                                    * T::EPSILON.to_f64()
                                    * T::from_usize(row.n).to_f64().sqrt()
                        );
                    }
                }
            }
        }
    }
    check::<f64>();
    check::<f32>();
}

fn expected_variance<T: ricemath_cheb::Float>(
    n: usize,
    k: usize,
    sd: &[T],
    first: bool,
    forward: bool,
) -> f64 {
    let m = if first { n } else { n - 1 };
    (0..n)
        .map(|j| {
            let weight = if n == 1 {
                1.0
            } else {
                let (a, b) = if forward { (j, k) } else { (k, j) };
                let r = if first { (2 * a + 1) * b } else { 2 * a * b };
                let mut w = libm::cos(
                    core::f64::consts::PI * T::from_usize(r).to_f64()
                        / T::from_usize(2 * m).to_f64(),
                );
                if forward {
                    w *= 2.0 / T::from_usize(m).to_f64();
                    if k == 0 || (!first && k == m) {
                        w *= 0.5;
                    }
                    if !first && (j == 0 || j == m) {
                        w *= 0.5;
                    }
                }
                w
            };
            (weight * sd[if sd.len() == 1 { 0 } else { j }].to_f64()).powi(2)
        })
        .sum()
}

fn check_uncertainty<T: ricemath_cheb::Float>() {
    use ricemath_cheb::transform::*;
    type U<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> Result<(), ricemath_cheb::Error>;
        let pairs: [(U<T>, bool, bool, bool); 8] = [
            (values_to_coeffs_u, false, true, false),
            (values_to_coeffs_fast_u, false, true, true),
            (values_first_to_coeffs_u, true, true, false),
            (values_first_to_coeffs_fast_u, true, true, true),
            (coeffs_to_values_u, false, false, false),
            (coeffs_to_values_fast_u, false, false, true),
            (coeffs_to_values_first_u, true, false, false),
            (coeffs_to_values_first_fast_u, true, false, true),
        ];
        for n in [1, 2, 3, 7, 16, 31] {
            let input: Vec<T> = (0..n)
                .map(|j| T::from_f64(libm::sin(T::from_usize(j).to_f64())))
                .collect();
            let mut out = vec![T::ZERO; n];
            let mut u = out.clone();
            let mut value = out.clone();
            let mut work = vec![T::ZERO; fast_work_len::<T>(n).unwrap()];
            for (run, first, forward, is_fast) in pairs {
                for sd in [
                    vec![T::from_f64(0.3)],
                    (0..n)
                        .map(|j| T::from_usize(j) / T::from_usize(n))
                        .collect(),
                    vec![T::ZERO; n],
                ] {
                    run(&input, &sd, &mut out, &mut u, &mut work).unwrap();
                    match (first, forward, is_fast) {
                        (false, true, false) => values_to_coeffs(&input, &mut value).unwrap(),
                        (true, true, false) => values_first_to_coeffs(&input, &mut value).unwrap(),
                        (false, false, false) => coeffs_to_values(&input, &mut value).unwrap(),
                        (true, false, false) => coeffs_to_values_first(&input, &mut value).unwrap(),
                        (false, true, true) => {
                            values_to_coeffs_fast(&input, &mut value, &mut work).unwrap();
                        }
                        (true, true, true) => {
                            values_first_to_coeffs_fast(&input, &mut value, &mut work).unwrap();
                        }
                        (false, false, true) => {
                            coeffs_to_values_fast(&input, &mut value, &mut work).unwrap();
                        }
                        (true, false, true) => {
                            coeffs_to_values_first_fast(&input, &mut value, &mut work).unwrap();
                        }
                    }
                    for k in 0..n {
                        assert_eq!(out[k].to_f64().to_bits(), value[k].to_f64().to_bits());
                        let variance = expected_variance(n, k, &sd, first, forward);
                        assert!(
                            (u[k].to_f64().powi(2) - variance).abs()
                                < 512.0 * T::EPSILON.to_f64() * variance.max(1.0),
                            "n={n} k={k}"
                        );
                    }
                }
                for sd in [
                    vec![],
                    vec![T::ZERO; n + 1],
                    vec![T::from_f64(-1.0)],
                    vec![T::INFINITY],
                    vec![T::from_f64(f64::NAN)],
                ] {
                    let e = run(&input, &sd, &mut out, &mut u, &mut work).unwrap_err();
                    assert!(matches!(
                        e,
                        ricemath_cheb::Error::InvalidInput {
                            name: "std_dev",
                            ..
                        } | ricemath_cheb::Error::LengthMismatch {
                            name: "std_dev",
                            ..
                        }
                    ));
                }
            }
        }
#[test]
fn fast_uncertainty_matches_squared_basis_and_bits() {
    check_uncertainty::<f64>();
    check_uncertainty::<f32>();
}

#[test]
fn fast_large_round_trip() {
    use ricemath_cheb::{Float, transform::*};
    fn check<T: Float>() {
        let largest = if cfg!(debug_assertions) { 12 } else { 20 };
        for power in [10, 12, largest] {
            let n = 1 << power;
            let mut seed = 123_u32;
            let c: Vec<T> = (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    T::from_f64(f64::from(seed) / f64::from(u32::MAX) - 0.5)
                })
                .collect();
            let mut v = vec![T::ZERO; n];
            let mut back = v.clone();
            let mut work = vec![T::ZERO; fast_work_len::<T>(n).unwrap()];
            for first in [false, true] {
                if first {
                    coeffs_to_values_first_fast(&c, &mut v, &mut work).unwrap();
                    values_first_to_coeffs_fast(&v, &mut back, &mut work).unwrap();
                } else {
                    coeffs_to_values_fast(&c, &mut v, &mut work).unwrap();
                    values_to_coeffs_fast(&v, &mut back, &mut work).unwrap();
                }
                let error = c
                    .iter()
                    .zip(&back)
                    .map(|(&a, &b)| (a - b).abs().to_f64())
                    .fold(0.0, f64::max);
                assert!(
                    error < 512.0 * T::EPSILON.to_f64() * f64::from(power),
                    "n={n} first={first}: {error}"
                );
                println!(
                    "round trip n={n} first={first} bits={} max_error={error:e}",
                    T::MANTISSA_DIGITS
                );
            }
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn fast_limits_scratch_and_atomic_errors() {
    use ricemath_cheb::{Error, transform::*};
    assert!(fast_work_len::<f32>(FAST_MAX_LEN).is_ok());
    assert!(matches!(
        fast_work_len::<f64>(FAST_MAX_LEN + 1),
        Err(Error::TooLarge { .. })
    ));
    assert!(fast_work_len::<f64>(0).is_err());
    let mut out = [9.0; 2];
    assert!(matches!(
        values_to_coeffs_fast(&[1.0, 2.0], &mut out, &mut []),
        Err(Error::SliceTooShort { name: "work", .. })
    ));
    assert_eq!(out, [9.0; 2]);
    let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
    assert!(coeffs_to_values_fast(&[f64::NAN, 1.0], &mut out, &mut work).is_err());
    assert!(values_first_to_coeffs_fast(&[1.0], &mut out, &mut work).is_err());
    let mut u = [8.0; 2];
    assert!(values_to_coeffs_fast_u(&[1.0, 2.0], &[-1.0], &mut out, &mut u, &mut work).is_err());
    assert_eq!(out, [9.0; 2]);
    assert_eq!(u, [8.0; 2]);
    values_to_coeffs_fast_u(&[1.0, 2.0], &[0.0], &mut out, &mut u, &mut work).unwrap();
    assert!(u.iter().all(|v| v.to_bits() == 0));
}
