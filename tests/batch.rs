//! Given a batch call, when it runs, then each element has the bits of the plain function.

use ricemath_cheb::batch::{eval_series_batch, eval_series_on_batch};
use ricemath_cheb::{Error, Interval, eval_series, eval_series_on};

const COEFFS: [f64; 5] = [0.5, -1.25, 0.75, 0.125, -0.0625];
const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn points(n: usize) -> Vec<f64> {
    let top = f64::from(u32::try_from(n.max(2)).unwrap()) - 1.0;
    (0..n)
        .map(|i| -1.0 + 2.0 * f64::from(u32::try_from(i).unwrap()) / top)
        .collect()
}

#[test]
fn bits_equal_plain_at_each_length() {
    let iv = Interval::new(-2.0, 6.0).unwrap();
    for n in LENGTHS {
        let xs = points(n);
        let mut out = vec![0.0; n];
        assert_eq!(eval_series_batch(&COEFFS, &xs, &mut out), Ok(()));
        for i in 0..n {
            assert_eq!(
                out[i].to_bits(),
                eval_series(&COEFFS, xs[i]).unwrap().to_bits()
            );
        }
        let ts: Vec<f64> = xs.iter().map(|x| 2.0 + 4.0 * x).collect();
        assert_eq!(eval_series_on_batch(iv, &COEFFS, &ts, &mut out), Ok(()));
        for i in 0..n {
            assert_eq!(
                out[i].to_bits(),
                eval_series_on(iv, &COEFFS, ts[i]).unwrap().to_bits()
            );
        }
    }
}

#[test]
fn invalid_element_gets_nan_and_first_index() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for n in [1usize, 65, 200] {
            let mut xs = points(n);
            let k = n / 2;
            xs[k] = bad;
            let mut out = vec![0.0; n];
            let err = eval_series_batch(&COEFFS, &xs, &mut out).unwrap_err();
            assert_eq!(err.index, Some(k));
            assert_eq!(err.error, eval_series(&COEFFS, bad).unwrap_err());
            for i in 0..n {
                if i == k {
                    assert!(out[i].is_nan());
                } else {
                    assert_eq!(
                        out[i].to_bits(),
                        eval_series(&COEFFS, xs[i]).unwrap().to_bits()
                    );
                }
            }
        }
    }
}

#[test]
fn first_of_two_invalid_elements_is_reported() {
    let mut xs = points(10);
    xs[7] = f64::NAN;
    xs[3] = f64::INFINITY;
    let mut out = vec![0.0; 10];
    let err = eval_series_batch(&COEFFS, &xs, &mut out).unwrap_err();
    assert_eq!(err.index, Some(3));
    assert!(out[3].is_nan() && out[7].is_nan());
}

#[test]
fn on_interval_invalid_element() {
    let iv = Interval::new(0.0, 4.0).unwrap();
    let ts = [1.0, f64::NAN, 3.0];
    let mut out = [0.0; 3];
    let err = eval_series_on_batch(iv, &COEFFS, &ts, &mut out).unwrap_err();
    assert_eq!(err.index, Some(1));
    assert_eq!(
        err.error,
        eval_series_on(iv, &COEFFS, f64::NAN).unwrap_err()
    );
    assert_eq!(
        out[2].to_bits(),
        eval_series_on(iv, &COEFFS, ts[2]).unwrap().to_bits()
    );
}

#[test]
fn length_errors() {
    let xs = points(5);
    let mut out = vec![0.0; 4];
    let err = eval_series_batch(&COEFFS, &xs, &mut out).unwrap_err();
    assert_eq!(err.index, None);
    assert_eq!(
        err.error,
        Error::LengthMismatch {
            name: "out",
            expected: 5,
            found: 4
        }
    );
    assert!(out.iter().all(|v| *v == 0.0));
    let iv = Interval::unit();
    let err = eval_series_on_batch(iv, &COEFFS, &xs, &mut out).unwrap_err();
    assert_eq!(
        err.error,
        Error::LengthMismatch {
            name: "out",
            expected: 5,
            found: 4
        }
    );
}

#[test]
fn invalid_shared_coeffs_have_the_plain_error() {
    let xs = points(3);
    let mut out = [0.0; 3];
    let err = eval_series_batch(&[], &xs, &mut out).unwrap_err();
    assert_eq!(err.index, None);
    assert_eq!(err.error, eval_series(&[], 0.0).unwrap_err());
    assert!(out.iter().all(|v| v.is_nan()));
    let bad = [1.0, f64::NAN];
    let err = eval_series_batch(&bad, &xs, &mut out).unwrap_err();
    assert_eq!(err.error, eval_series(&bad, 0.0).unwrap_err());
}
