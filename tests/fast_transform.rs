//! Fast cosine transforms: direct comparison, fixture replay, and round trips.
mod common;
use ricemath_cheb::transform::*;

#[test]
fn fast_fixtures() {
    for kind in ["first", "second"] {
        let first = kind == "first";
        assert_eq!(
            common::seed::replay_values_to_coeffs::<f64, _>(kind, |v, c| {
                let mut w = vec![0.0; fast_work_len::<f64>(v.len())?];
                if first {
                    values_first_to_coeffs_fast(v, c, &mut w)
                } else {
                    values_to_coeffs_fast(v, c, &mut w)
                }
            }),
            32
        );
        assert_eq!(
            common::seed::replay_coeffs_to_values::<f64, _>(kind, |c, v| {
                let mut w = vec![0.0; fast_work_len::<f64>(c.len())?];
                if first {
                    coeffs_to_values_first_fast(c, v, &mut w)
                } else {
                    coeffs_to_values_fast(c, v, &mut w)
                }
            }),
            32
        );
    }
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
fn fast_large_round_trip() {
    let n = 1 << 20;
    let mut state = 17_u64;
    let c: Vec<f64> = (0..n)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX) - 0.5
        })
        .collect();
    let mut v = vec![0.0; n];
    let mut back = v.clone();
    let mut w = vec![0.0; fast_work_len::<f64>(n).unwrap()];
    for first in [true, false] {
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
}
