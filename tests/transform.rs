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
    for n in (1..=200).chain([4097]) {
        let v: Vec<f64> = (0..n).map(|j| libm::sin(j as f64 * 1.7)).collect();
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut work = vec![0.0; fast_work_len::<f64>(n).unwrap()];
        type Direct = fn(&[f64], &mut [f64]) -> Result<(), ricemath_cheb::Error>;
        type Fast = fn(&[f64], &mut [f64], &mut [f64]) -> Result<(), ricemath_cheb::Error>;
        let pairs: [(Direct, Fast); 4] = [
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
                    (x - y).abs() < 256.0 * f64::EPSILON * scale * (n as f64).sqrt(),
                    "n={n}: {x} {y}"
                );
            }
        }
    }
}
