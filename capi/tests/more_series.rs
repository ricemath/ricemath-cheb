//! Given the fixture rows of the eight added routines, the C exports give the bits of the Rust core.
use core::ptr::{null, null_mut};
use ricemath_cheb::Float;
use ricemath_cheb::Interval;
use ricemath_cheb_capi::*;

fn input<T>(s: &[T]) -> RmChebSlice<T> {
    RmChebSlice {
        ptr: if s.is_empty() { null() } else { s.as_ptr() },
        len: s.len(),
    }
}
fn output<T>(s: &mut [T]) -> RmChebSliceMut<T> {
    RmChebSliceMut {
        ptr: if s.is_empty() {
            null_mut()
        } else {
            s.as_mut_ptr()
        },
        len: s.len(),
    }
}
fn list<T: core::str::FromStr>(field: &str) -> Vec<T> {
    if field.is_empty() || field == "-" {
        return Vec::new();
    }
    let parsed: Result<Vec<T>, _> = field.split(',').map(str::parse).collect();
    assert!(parsed.is_ok(), "numeric field");
    parsed.ok().unwrap_or_default()
}
fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect()
}

fn detail() -> RmChebErrorDetail {
    // SAFETY: the struct holds plain integers, floats and char arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}
fn same<T: Copy + Bits>(a: &[T], b: &[T]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.bits() == y.bits()) && a.len() == b.len()
}
trait Bits {
    fn bits(self) -> u64;
}
macro_rules! bits_of {
    ($($t:ty),*) => {$(impl Bits for $t { fn bits(self) -> u64 { u64::from(self.to_bits()) } })*};
}
bits_of!(f64, f32);

macro_rules! suite {
    ($test:ident, $t:ty, $suffix:literal, [$mx:ident, $fm:ident, $tm:ident, $da:ident, $dn:ident, $ib:ident, $cc:ident, $fj:ident]) => {
        mod $test {
            use super::*;
            #[test]
            fn monomial() {
                let (mut calls, mut errors) = (0, 0);
                for row in rows(include_str!(concat!(
                    "../../tests/data/monomial",
                    $suffix,
                    ".tsv"
                ))) {
                    let is_error = row[1] == "error";
                    let a: Vec<$t> = match (is_error, row[2]) {
                        (true, "empty") => vec![],
                        (true, _) => vec![<$t>::NAN],
                        _ => list::<$t>(row[1]),
                    };
                    let out_len = if is_error {
                        2
                    } else {
                        list::<$t>(row[2]).len()
                    };
                    let mut want = vec![<$t>::NAN; out_len];
                    let mut got = want.clone();
                    let mut work = vec![<$t>::from(1u8); 2 * a.len() + 1];
                    let mut work2 = work.clone();
                    let mut d = detail();
                    let (core, status) = match row[0] {
                        "series_multiply_x" => (
                            ricemath_cheb::algebra::series_multiply_x(&a, &mut want),
                            // SAFETY: live disjoint vectors; empty slices use null.
                            unsafe { $mx(input(&a), output(&mut got), &mut d) },
                        ),
                        "series_from_monomial" => (
                            ricemath_cheb::algebra::series_from_monomial(&a, &mut want),
                            // SAFETY: live disjoint vectors; empty slices use null.
                            unsafe { $fm(input(&a), output(&mut got), &mut d) },
                        ),
                        _ => (
                            ricemath_cheb::algebra::series_to_monomial(&a, &mut want, &mut work2),
                            // SAFETY: live disjoint vectors; empty slices use null.
                            unsafe { $tm(input(&a), output(&mut got), output(&mut work), &mut d) },
                        ),
                    };
                    assert_eq!(status == 0, core.is_ok(), "{row:?}");
                    assert_eq!(is_error, core.is_err(), "{row:?}");
                    errors += usize::from(core.is_err());
                    assert!(same(&want, &got) && same(&work, &work2), "{row:?}");
                    if !is_error {
                        let oracle = list::<f64>(row[2]);
                        let units = list::<f64>(row[3]);
                        assert_eq!(got.len(), oracle.len());
                        for ((v, o), u) in got.iter().zip(oracle).zip(units) {
                            assert!(
                                (v.to_f64() - o).abs() <= row[4].parse::<f64>().unwrap() * u,
                                "{row:?}"
                            );
                        }
                    }
                    calls += 1;
                }
                assert_eq!((calls, errors), (33, 6));
            }
            #[test]
            fn calculus() {
                let mut counts = [0; 3];
                for row in rows(include_str!(concat!(
                    "../../tests/data/calculus2",
                    $suffix,
                    ".tsv"
                ))) {
                    if row.len() < 8 || row[0] == "integral" {
                        continue;
                    }
                    let Ok(iv) =
                        Interval::new(row[1].parse::<$t>().unwrap(), row[2].parse::<$t>().unwrap())
                    else {
                        continue;
                    };
                    let civ = RmChebInterval {
                        a: iv.a(),
                        b: iv.b(),
                    };
                    let c: Vec<$t> = list::<$t>(row[3]);
                    let (u, v) = (row[4].parse::<$t>().unwrap(), row[5].parse::<$t>().unwrap());
                    let m: usize = row[6].parse().unwrap();
                    let (mut d, mut got) = (detail(), <$t>::NAN);
                    let mut got_n = vec![<$t>::NAN; c.len()];
                    let mut want_n = got_n.clone();
                    // SAFETY: live disjoint storage; empty slices use null.
                    let (status, want) = unsafe {
                        match row[0] {
                            "derivative_at" => {
                                counts[0] += 1;
                                (
                                    $da(civ, input(&c), u, &mut got, &mut d),
                                    ricemath_cheb::calculus::derivative_at(iv, &c, u),
                                )
                            }
                            "derivative_n" => {
                                counts[1] += 1;
                                let r =
                                    ricemath_cheb::calculus::derivative_n(iv, &c, m, &mut want_n);
                                (
                                    $dn(civ, input(&c), m, output(&mut got_n), &mut d),
                                    r.map(|()| 0.0),
                                )
                            }
                            _ => {
                                counts[2] += 1;
                                (
                                    $ib(civ, input(&c), u, v, &mut got, &mut d),
                                    ricemath_cheb::calculus::integral_between(iv, &c, u, v),
                                )
                            }
                        }
                    };
                    assert_eq!(status == 0, want.is_ok(), "{row:?}");
                    if want.is_ok() {
                        let oracle = list::<f64>(row[7]);
                        let actual = if row[0] == "derivative_n" {
                            got_n.clone()
                        } else {
                            vec![got]
                        };
                        assert_eq!(actual.len(), oracle.len());
                        for (v, o) in actual.iter().zip(oracle) {
                            assert!(
                                (v.to_f64() - o).abs()
                                    <= row[9].parse::<f64>().unwrap()
                                        * row[10].parse::<f64>().unwrap(),
                                "{row:?}"
                            );
                        }
                        if row[0] == "derivative_n" {
                            assert!(same(&want_n, &got_n), "{row:?}");
                        } else {
                            assert_eq!(got.to_bits(), want.unwrap().to_bits(), "{row:?}");
                        }
                    }
                }
                assert!(counts.iter().all(|&n| n > 0), "{counts:?}");
            }
            #[test]
            fn weights() {
                for row in rows(include_str!(concat!(
                    "../../tests/data/quad_weights",
                    $suffix,
                    ".tsv"
                ))) {
                    let n: usize = row[1].parse().unwrap();
                    let (mut a, mut b) = (vec![<$t>::NAN; n], vec![<$t>::NAN; n]);
                    let (mut c, mut e) = (a.clone(), a.clone());
                    let mut d = detail();
                    let r1 = ricemath_cheb::calculus::clenshaw_curtis_weights(&mut a);
                    let r2 = ricemath_cheb::calculus::fejer_weights(&mut b);
                    // SAFETY: live disjoint vectors.
                    let s1 = unsafe { $cc(output(&mut c), &mut d) };
                    // SAFETY: live disjoint vectors.
                    let s2 = unsafe { $fj(output(&mut e), &mut d) };
                    assert_eq!((s1 == 0, s2 == 0), (r1.is_ok(), r2.is_ok()), "{row:?}");
                    assert!(same(&a, &c) && same(&b, &e));
                    if r1.is_err() {
                        continue;
                    }
                    let bound = row[6].parse::<f64>().unwrap() * row[7].parse::<f64>().unwrap();
                    for (got, field) in [(&c, row[2]), (&e, row[4])] {
                        let oracle = list::<f64>(field);
                        assert_eq!(got.len(), oracle.len());
                        for (v, o) in got.iter().zip(oracle) {
                            assert!((v.to_f64() - o).abs() <= bound);
                        }
                    }
                }
            }
        }
    };
}
suite!(
    more_series_f64,
    f64,
    "",
    [
        rm_cheb_series_multiply_x,
        rm_cheb_series_from_monomial,
        rm_cheb_series_to_monomial,
        rm_cheb_derivative_at,
        rm_cheb_derivative_n,
        rm_cheb_integral_between,
        rm_cheb_clenshaw_curtis_weights,
        rm_cheb_fejer_weights
    ]
);
suite!(
    more_series_f32,
    f32,
    "_f32",
    [
        rm_cheb_series_multiply_x_f32,
        rm_cheb_series_from_monomial_f32,
        rm_cheb_series_to_monomial_f32,
        rm_cheb_derivative_at_f32,
        rm_cheb_derivative_n_f32,
        rm_cheb_integral_between_f32,
        rm_cheb_clenshaw_curtis_weights_f32,
        rm_cheb_fejer_weights_f32
    ]
);
