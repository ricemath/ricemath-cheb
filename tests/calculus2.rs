//! Generated reference, identity and boundary tests for the calculus extension.
use ricemath_cheb::calculus::{
    definite_integral, derivative, derivative_at, derivative_n, integral_between,
};
use ricemath_cheb::{Error, Float, Interval, MAX_LEN, eval_series_on};

fn replay<T: Float>(data: &str) {
    // Given generated rows, when each routine runs, then O, X and P agree within the bound.
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let number = |s: &str| T::from_f64(s.parse().unwrap());
        let list = |s: &str| {
            s.split(',')
                .filter(|s| !s.is_empty())
                .map(number)
                .collect::<Vec<_>>()
        };
        let iv = Interval::new(number(f[1]), number(f[2])).unwrap();
        let (c, u, v, m) = (
            list(f[3]),
            number(f[4]),
            number(f[5]),
            f[6].parse().unwrap(),
        );
        let mut out = vec![T::ONE; c.len()];
        let result = match f[0] {
            "derivative_at" => derivative_at(iv, &c, u).map(|y| vec![y]),
            "derivative_n" => derivative_n(iv, &c, m, &mut out).map(|()| out.clone()),
            "integral_between" => integral_between(iv, &c, u, v).map(|y| vec![y]),
            _ => panic!("unknown operation"),
        };
        if let Some((variant, name)) = f[7].split_once(':') {
            match result.unwrap_err() {
                Error::EmptySlice { name: actual } => {
                    assert_eq!((variant, name), ("EmptySlice", actual));
                }
                Error::InvalidInput { name: actual, .. } => {
                    assert_eq!((variant, name), ("InvalidInput", actual));
                }
                other => panic!("unexpected error {other:?}"),
            }
            assert!(out.iter().all(|&x| x == T::ONE));
            continue;
        }
        let actual = result.unwrap();
        let bound = f[9].parse::<f64>().unwrap() * f[10].parse::<f64>().unwrap();
        let close = |a: T, b: T| {
            assert!(
                (a.to_f64() - b.to_f64()).abs() <= bound,
                "{line}: {a} != {b}"
            );
        };
        for ((&a, o), x) in actual.iter().zip(list(f[7])).zip(list(f[8])) {
            close(a, o);
            close(a, x);
        }
        let mut d = vec![T::ZERO; c.len()];
        derivative(iv, &c, &mut d).unwrap();
        if f[0] == "derivative_at" {
            close(actual[0], eval_series_on(iv, &d, u).unwrap());
        } else if f[0] == "derivative_n" {
            if m == 1 {
                for (&a, b) in actual.iter().zip(d) {
                    close(a, b);
                }
            }
        } else {
            close(actual[0], -integral_between(iv, &c, v, u).unwrap());
            close(
                integral_between(iv, &c, iv.a(), iv.b()).unwrap(),
                definite_integral(iv, &c).unwrap(),
            );
        }
    }
}

#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/calculus2.tsv"));
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/calculus2_f32.tsv"));
}

fn boundaries<T: Float>() {
    // Given invalid lengths, when called, then coefficient errors precede output errors without writes.
    let iv = Interval::unit();
    let mut out = [T::ONE];
    for (c, expected) in [
        (vec![], Error::EmptySlice { name: "coeffs" }),
        (
            vec![T::INFINITY; MAX_LEN + 1],
            Error::TooLarge {
                name: "coeffs",
                value: MAX_LEN + 1,
                max: MAX_LEN,
            },
        ),
    ] {
        assert_eq!(derivative_n(iv, &c, usize::MAX, &mut out), Err(expected));
        assert_eq!(derivative_at(iv, &c, T::INFINITY), Err(expected));
        assert_eq!(
            integral_between(iv, &c, T::INFINITY, T::INFINITY),
            Err(expected)
        );
        assert_eq!(out, [T::ONE]);
    }
    assert!(matches!(
        derivative_n(iv, &[T::ONE; 2], 0, &mut out),
        Err(Error::LengthMismatch {
            name: "out",
            expected: 2,
            found: 1
        })
    ));
    assert_eq!(out, [T::ONE]);
    // Given a full-length constant and maximal order, when called, then all routines accept the boundary.
    let mut c = vec![T::ZERO; MAX_LEN];
    c[0] = T::ONE;
    let mut d = vec![T::ONE; MAX_LEN];
    derivative_n(iv, &c, usize::MAX, &mut d).unwrap();
    assert!(d.iter().all(|&x| x == T::ZERO));
    assert_eq!(derivative_at(iv, &c, T::ONE), Ok(T::ZERO));
    assert_eq!(integral_between(iv, &c, -T::ONE, T::ONE), Ok(T::TWO));
}
#[test]
fn input_boundaries() {
    boundaries::<f64>();
    boundaries::<f32>();
}
