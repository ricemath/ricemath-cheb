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
fn finite_point_with_nan_result_keeps_its_index() {
    let xs = [0.0, f64::MAX, 0.5];
    for on in [false, true] {
        let scalar = |x| {
            if on {
                eval_series_on(Interval::unit(), &COEFFS, x)
            } else {
                eval_series(&COEFFS, x)
            }
        };
        let expected_error = scalar(xs[1]).unwrap_err();
        let mut out = [0.0; 3];
        let error = if on {
            eval_series_on_batch(Interval::unit(), &COEFFS, &xs, &mut out)
        } else {
            eval_series_batch(&COEFFS, &xs, &mut out)
        }
        .unwrap_err();
        assert_eq!(error.index, Some(1));
        assert_eq!(error.error, expected_error);
        assert!(out[1].is_nan());
        for i in [0, 2] {
            assert_eq!(out[i].to_bits(), scalar(xs[i]).unwrap().to_bits());
        }
    }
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

#[test]
fn both_calls_cover_each_length_and_isolated_error() {
    for on in [false, true] {
        let call = |xs: &[f64], out: &mut [f64]| {
            if on {
                eval_series_on_batch(Interval::unit(), &COEFFS, xs, out)
            } else {
                eval_series_batch(&COEFFS, xs, out)
            }
        };
        for n in LENGTHS {
            let xs = points(n);
            for m in [Some(n + 1), n.checked_sub(1)].into_iter().flatten() {
                let mut out = vec![7.0; m];
                let error = call(&xs, &mut out).unwrap_err();
                assert_eq!(error.index, None);
                assert_eq!(
                    error.error,
                    Error::LengthMismatch {
                        name: "out",
                        expected: n,
                        found: m,
                    }
                );
                assert_eq!(out, vec![7.0; m]);
            }
            if n == 0 {
                continue;
            }
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut xs = xs.clone();
                let k = n / 2;
                xs[k] = bad;
                let mut out = vec![0.0; n];
                let error = call(&xs, &mut out).unwrap_err();
                assert_eq!(error.index, Some(k));
                let scalar = |x| {
                    if on {
                        eval_series_on(Interval::unit(), &COEFFS, x)
                    } else {
                        eval_series(&COEFFS, x)
                    }
                };
                assert_eq!(error.error, scalar(bad).unwrap_err());
                assert!(out[k].is_nan());
                for (i, value) in out.iter().enumerate() {
                    if i != k {
                        assert_eq!(value.to_bits(), scalar(xs[i]).unwrap().to_bits());
                    }
                }
            }
        }
    }
}

#[test]
fn benchmark_page_names_each_choice_and_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/benchmarks.md").is_file() {
        eprintln!("Batch benchmark page needs the repository docs folder; skipped");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/benchmarks.md")).unwrap();
    for name in ["eval_series", "eval_series_on"] {
        let prefix = format!("| `{name}` | `{name}_batch` | yes | ");
        let row = page.lines().find(|line| line.starts_with(&prefix)).unwrap();
        assert!(row[prefix.len()..].trim_end_matches('|').trim().len() > 20);
    }
}
