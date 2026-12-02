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
fn replay<T: Float>(data: &str) {
    let parse = |s: &str| s.parse::<f64>().unwrap();
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] == "error" {
            for (&case, first) in fields[1..].iter().flat_map(|c| [(c, false), (c, true)]) {
                let nan = T::from_f64(f64::NAN);
                let y = match case {
                    "empty" => vec![],
                    "large" => vec![T::ZERO; MAX_LEN + 1],
                    "values_nan" | "order" => vec![nan],
                    "values_inf" => vec![T::INFINITY],
                    _ => vec![T::ONE],
                };
                let x = if case == "x_inf" { T::INFINITY } else { nan };
                match (case, eval(first, &y, x).unwrap_err()) {
                    ("empty", Error::EmptySlice { name: "values" }) => {}
                    (
                        "large",
                        Error::TooLarge {
                            name: "values",
                            value,
                            max,
                        },
                    ) => {
                        assert_eq!((value, max), (MAX_LEN + 1, MAX_LEN));
                    }
                    (case, Error::InvalidInput { name, .. }) => {
                        let expected = if case.starts_with("x_") {
                            "x"
                        } else {
                            "values"
                        };
                        assert_eq!(name, expected);
                    }
                    _ => panic!("wrong error variant"),
                }
            }
            continue;
        }
        for (kind, pair) in fields[2..].chunks_exact(2).enumerate() {
            let first = kind == 1;
            let y: Vec<_> = pair[0].split(',').map(|s| T::from_f64(parse(s))).collect();
            let p = points::<T>(first, y.len());
            for query in pair[1].split(';') {
                let q: Vec<_> = query.split(',').collect();
                let x = q[0].strip_prefix('n').map_or_else(
                    || T::from_f64(parse(q[0])),
                    |j| p[j.parse::<usize>().unwrap()],
                );
                let oracle = parse(q[1]);
                let bound = parse(q[2]) * parse(q[3]);
                let got = eval(first, &y, x).unwrap().to_f64();
                assert!((got - oracle).abs() <= bound, "{line}: {query}: got {got}");
                let t = x.to_f64();
                if fields[1] == "poly5" && y.len() > 5 {
                    assert!((got - ((5.0 * t * t - 6.0) * t * t + 0.5)).abs() <= bound);
                }
                if fields[1] == "runge" {
                    assert!((got + eval(first, &y, -x).unwrap().to_f64()).abs() <= 2.0 * bound);
                }
                // Route X uses independent numpy chebfit, chebder and chebval values.
                assert!((got - parse(q[4])).abs() <= bound + 1e-10 * (1.0 + oracle.abs()));
                rows += 1;
            }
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
                .chain([T::from_f64(0.234_375), T::ONE, -T::ONE])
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
