//! Derivatives from samples: oracle, coarse numpy check, and polynomial properties.
use ricemath_cheb::barycentric::{barycentric_derivative, barycentric_derivative_first};
use ricemath_cheb::{Error, Float, MAX_LEN, chebyshev_points_first, chebyshev_points_second};

fn eval<T: Float>(first: bool, y: &[T], x: T) -> Result<T, Error> {
    if first {
        barycentric_derivative_first(y, x)
    } else {
        barycentric_derivative(y, x)
    }
}
fn points<T: Float>(first: bool, n: usize) -> Vec<T> {
    let mut p = vec![T::ZERO; n];
    if first {
        chebyshev_points_first(&mut p)
    } else {
        chebyshev_points_second(&mut p)
    }
    .unwrap();
    p
}
#[test]
fn missing_routines_polynomial() {
    for first in [false, true] {
        let p = points::<f64>(first, 8);
        let y: Vec<_> = p.iter().map(|x| x * x).collect();
        for x in p.into_iter().chain([0.234375, -1.0, 1.0]) {
            assert!((eval(first, &y, x).unwrap() - 2.0 * x).abs() < 1e-12);
        }
    }
}

fn replay<T: Float>(data: &str) {
    let parse = |s: &str| s.parse::<f64>().unwrap();
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] == "error" {
            for first in [false, true] {
                let nan = T::from_f64(f64::NAN);
                let (y, x, expected) = match fields[1] {
                    "empty" => (vec![], nan, Error::EmptySlice { name: "values" }),
                    "large" => (
                        vec![T::ZERO; MAX_LEN + 1],
                        nan,
                        Error::TooLarge {
                            name: "values",
                            value: MAX_LEN + 1,
                            max: MAX_LEN,
                        },
                    ),
                    "values_nan" | "order" => (
                        vec![nan],
                        nan,
                        Error::InvalidInput {
                            name: "values",
                            reason: "every value must be finite",
                        },
                    ),
                    "values_inf" => (
                        vec![T::INFINITY],
                        T::ZERO,
                        Error::InvalidInput {
                            name: "values",
                            reason: "every value must be finite",
                        },
                    ),
                    "x_nan" => (
                        vec![T::ONE],
                        nan,
                        Error::InvalidInput {
                            name: "x",
                            reason: "must be finite",
                        },
                    ),
                    "x_inf" => (
                        vec![T::ONE],
                        T::INFINITY,
                        Error::InvalidInput {
                            name: "x",
                            reason: "must be finite",
                        },
                    ),
                    _ => panic!("unknown error row"),
                };
                assert_eq!(eval(first, &y, x), Err(expected));
            }
            continue;
        }
        let first = fields[1] == "1";
        let y: Vec<_> = fields[3]
            .split(',')
            .map(|s| T::from_f64(parse(s)))
            .collect();
        let p = points::<T>(first, y.len());
        for query in fields[4].split(';') {
            let q: Vec<_> = query.split(',').collect();
            let x = q[0].strip_prefix('n').map_or_else(
                || T::from_f64(parse(q[0])),
                |j| p[j.parse::<usize>().unwrap()],
            );
            let oracle = parse(q[1]);
            let bound = parse(q[2]) * parse(q[3]);
            let got = eval(first, &y, x).unwrap().to_f64();
            assert!((got - oracle).abs() <= bound, "{line}: {query}: got {got}");
            // Route X uses independent numpy chebfit, chebder and chebval values.
            assert!((got - parse(q[4])).abs() <= bound + 1e-10 * (1.0 + oracle.abs()));
            rows += 1;
        }
    }
    assert!(rows > 150);
}
#[test]
fn oracle_and_numpy_f64() {
    replay::<f64>(include_str!("data/bary_derivative.tsv"));
}
#[test]
fn oracle_and_numpy_f32() {
    replay::<f32>(include_str!("data/bary_derivative_f32.tsv"));
}

fn properties<T: Float>() {
    for first in [false, true] {
        for n in [1, 2, 3, 8, 17, 33] {
            let p = points::<T>(first, n);
            let y: Vec<_> = p
                .iter()
                .map(|&x| if n > 2 { x * x } else { T::ONE })
                .collect();
            for x in p
                .iter()
                .copied()
                .chain([T::from_f64(0.234375), T::ONE, -T::ONE])
            {
                let got = eval(first, &y, x).unwrap();
                let expected = if n > 2 { T::TWO * x } else { T::ZERO };
                // A conservative polynomial bound for these degrees and lengths.
                let bound = T::from_usize(32 * n * n) * T::EPSILON;
                assert!((got - expected).abs() <= bound);
                assert!((got + eval(first, &y, -x).unwrap()).abs() <= T::TWO * bound);
            }
            for x in p {
                assert_eq!(eval(first, &vec![T::ONE; n], x), Ok(T::ZERO));
            }
        }
    }
}
#[test]
fn polynomial_symmetry_and_constants() {
    properties::<f64>();
    properties::<f32>();
}
