//! Fast cosine transforms: direct comparison, fixture replay, and round trips.
mod common;
use ricemath_cheb::transform::*;

fn replay_fast<T: ricemath_cheb::Float>() {
    for kind in ["first", "second"] {
        let (_, rows) = common::seed::coeff_rows::<T>(kind);
        let mut fails = Vec::new();
        for r in rows {
            let mut w = vec![T::ZERO; fast_work_len::<T>(r.n).unwrap()];
            let v: Vec<T> = r.values.iter().map(|&x| T::from_f64(x)).collect();
            let c: Vec<T> = r.coeffs.iter().map(|&x| T::from_f64(x)).collect();
            let mut out = vec![T::ZERO; r.n];
            if kind == "first" {
                values_first_to_coeffs_fast(&v, &mut out, &mut w).unwrap();
            } else {
                values_to_coeffs_fast(&v, &mut out, &mut w).unwrap();
            }
            let scale = <f64 as ricemath_cheb::Float>::from_usize(r.n).sqrt() * common::eps::<T>();
            common::seed::compare_list(
                &r.label(),
                &out,
                &r.coeffs,
                r.k_vc * scale * r.vscale,
                &mut fails,
            );
            if kind == "first" {
                coeffs_to_values_first_fast(&c, &mut out, &mut w).unwrap();
            } else {
                coeffs_to_values_fast(&c, &mut out, &mut w).unwrap();
            }
            common::seed::compare_list(
                &r.label(),
                &out,
                &r.values,
                r.k_cv * scale * r.csum,
                &mut fails,
            );
        }
        common::finish(kind, &fails);
    }
}
#[test]
fn fast_fixtures() {
    replay_fast::<f64>();
    replay_fast::<f32>();
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}

#[test]
fn fast_direct_agreement() {
    for n in (1..=200).chain([4097]) {
        let v: Vec<f64> = (0..n)
            .map(|j| f64::from(u32::try_from(j * 37 % 101).unwrap()) / 101.0 - 0.5)
            .collect();
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut w = vec![0.0; fast_work_len::<f64>(n).unwrap()];
        for first in [false, true] {
            if first {
                values_first_to_coeffs(&v, &mut a).unwrap();
                values_first_to_coeffs_fast(&v, &mut b, &mut w).unwrap();
            } else {
                values_to_coeffs(&v, &mut a).unwrap();
                values_to_coeffs_fast(&v, &mut b, &mut w).unwrap();
            }
            for (x, y) in a.iter().zip(&b) {
                assert!((x - y).abs() < 2e-11, "n={n}: {x} {y}");
            }
            if first {
                coeffs_to_values_first(&v, &mut a).unwrap();
                coeffs_to_values_first_fast(&v, &mut b, &mut w).unwrap();
            } else {
                coeffs_to_values(&v, &mut a).unwrap();
                coeffs_to_values_fast(&v, &mut b, &mut w).unwrap();
            }
            for (x, y) in a.iter().zip(&b) {
                assert!((x - y).abs() < 2e-7, "n={n}: {x} {y}");
            }
        }
    }
}

#[test]
fn fast_f32_direct_agreement() {
    for n in (1..=200).chain([4097]) {
        let v: Vec<f32> = (0..n)
            .map(|j| f32::from(u16::try_from(j * 37 % 101).unwrap()) / 101.0 - 0.5)
            .collect();
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut w = vec![0.0; fast_work_len::<f32>(n).unwrap()];
        type Direct = fn(&[f32], &mut [f32]) -> Result<(), ricemath_cheb::Error>;
        type Fast = fn(&[f32], &mut [f32], &mut [f32]) -> Result<(), ricemath_cheb::Error>;
        let direct: [Direct; 4] = [
            values_to_coeffs,
            values_first_to_coeffs,
            coeffs_to_values,
            coeffs_to_values_first,
        ];
        let fast: [Fast; 4] = [
            values_to_coeffs_fast,
            values_first_to_coeffs_fast,
            coeffs_to_values_fast,
            coeffs_to_values_first_fast,
        ];
        for (i, (direct, fast)) in direct.into_iter().zip(fast).enumerate() {
            let forward = i < 2;
            direct(&v, &mut a).unwrap();
            fast(&v, &mut b, &mut w).unwrap();
            let nf = f64::from(u32::try_from(n).unwrap());
            let bound = if forward {
                1e-4
            } else {
                256.0 * f64::from(f32::EPSILON) * nf * 0.5 * nf.sqrt()
            };
            for (x, y) in a.iter().zip(&b) {
                assert!(f64::from((x - y).abs()) <= bound, "n={n}: {x} {y}");
            }
        }
    }
}

fn large_round_trip(first: bool) {
    let n = 1 << 20;
    let mut state = 17_u64;
    let c: Vec<f64> = (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX) - 0.5
        })
        .collect();
    let mut v = vec![0.0; n];
    let mut back = v.clone();
    let mut w = vec![0.0; fast_work_len::<f64>(n).unwrap()];
    if first {
        coeffs_to_values_first_fast(&c, &mut v, &mut w).unwrap();
        values_first_to_coeffs_fast(&v, &mut back, &mut w).unwrap();
    } else {
        coeffs_to_values_fast(&c, &mut v, &mut w).unwrap();
        values_to_coeffs_fast(&v, &mut back, &mut w).unwrap();
    }
    for (x, y) in c.iter().zip(&back) {
        assert!((x - y).abs() < 2e-10);
    }
}

#[test]
fn fast_large_round_trip_first() {
    large_round_trip(true);
}
#[test]
fn fast_large_round_trip_second() {
    large_round_trip(false);
}

#[test]
fn fast_limits_and_errors() {
    use ricemath_cheb::Error;
    let big = vec![0.0_f32; FAST_MAX_LEN + 1];
    for f in [
        values_to_coeffs_fast::<f32>,
        values_first_to_coeffs_fast,
        coeffs_to_values_fast,
        coeffs_to_values_first_fast,
    ] {
        let mut out = [7.0];
        assert!(matches!(
            f(&big, &mut out, &mut []),
            Err(Error::TooLarge {
                max: FAST_MAX_LEN,
                ..
            })
        ));
        assert!(matches!(
            f(&[], &mut out, &mut []),
            Err(Error::EmptySlice { .. })
        ));
        assert!(matches!(
            f(&[f32::NAN], &mut out, &mut []),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            f(&[1.0, 2.0], &mut out, &mut []),
            Err(Error::LengthMismatch { .. })
        ));
        assert!(matches!(
            f(&[1.0], &mut out, &mut []),
            Err(Error::SliceTooShort { .. })
        ));
        assert_eq!(out, [7.0]);
        let count = fast_work_len::<f32>(1).unwrap();
        let mut work = vec![0.0; count + 1];
        *work.last_mut().unwrap() = 9.0;
        f(&[-2.0], &mut out, work.get_mut(..count).unwrap()).unwrap();
        assert_eq!(out, [-2.0]);
        assert_eq!(work.last(), Some(&9.0));
    }
}

#[test]
fn direct_limit_stays_4097() {
    use ricemath_cheb::Error;
    let direct_big = vec![0.0_f32; 4098];
    for f in [
        values_to_coeffs::<f32>,
        values_first_to_coeffs,
        coeffs_to_values,
        coeffs_to_values_first,
    ] {
        assert!(matches!(
            f(&direct_big, &mut []),
            Err(Error::TooLarge { max: 4097, .. })
        ));
    }
    assert!(fast_work_len::<f64>(0).is_err());
    assert!(fast_work_len::<f64>(FAST_MAX_LEN + 1).is_err());
    assert!(fast_work_len::<f64>(FAST_MAX_LEN).is_ok());
}
