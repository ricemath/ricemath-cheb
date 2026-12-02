//! Generated quadrature rows and polynomial identities.
use ricemath_cheb::calculus::{clenshaw_curtis_weights, definite_integral, fejer_weights};
use ricemath_cheb::{
    Error, Float, Interval, MAX_LEN, chebyshev_points_first, chebyshev_points_second,
};
fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        for first in [false, true] {
            let mut w = vec![T::INFINITY; n];
            let result = if first {
                fejer_weights(&mut w)
            } else {
                clenshaw_curtis_weights(&mut w)
            };
            if n == 0 || n > MAX_LEN {
                let expected = if n == 0 {
                    Error::EmptySlice { name: "out" }
                } else {
                    Error::TooLarge {
                        name: "out",
                        value: n,
                        max: MAX_LEN,
                    }
                };
                assert_eq!(result, Err(expected));
                assert_eq!(
                    f[2],
                    if n == 0 {
                        "EmptySlice:out"
                    } else {
                        "TooLarge:out"
                    }
                );
                assert!(w.iter().all(|&x| x == T::INFINITY));
                continue;
            }
            result.unwrap();
            let bound = f[6].parse::<f64>().unwrap() * f[7].parse::<f64>().unwrap();
            for column in if first { [4, 5] } else { [2, 3] } {
                let expected: Vec<f64> = f[column].split(',').map(|x| x.parse().unwrap()).collect();
                assert_eq!(expected.len(), n);
                for (&a, b) in w.iter().zip(expected) {
                    assert!(
                        (a.to_f64() - b).abs() <= bound,
                        "n={n}, first={first}: {a:?}, {b}, bound={bound}"
                    );
                }
            }
            // Given valid nodes, when weights run, then mass, symmetry and every interpolated mode hold.
            let eps = T::EPSILON.to_f64();
            assert!(
                (w.iter().map(|x| x.to_f64()).sum::<f64>() - 2.0).abs() <= 16.0 * eps * n as f64
            );
            for (&a, &b) in w.iter().zip(w.iter().rev()) {
                assert!((a - b).abs().to_f64() <= 4.0 * eps);
            }
            let mut nodes = vec![T::ZERO; n];
            if first {
                chebyshev_points_first(&mut nodes)
            } else {
                chebyshev_points_second(&mut nodes)
            }
            .unwrap();
            let (mut previous, mut current) = (vec![T::ONE; n], nodes.clone());
            for k in 0..n {
                let mode = if k == 0 { &previous } else { &current };
                let sum: T = w.iter().zip(mode).fold(T::ZERO, |s, (&a, &b)| s + a * b);
                let mut c = vec![T::ZERO; n];
                c[k] = T::ONE;
                assert!(
                    (sum - definite_integral(Interval::unit(), &c).unwrap())
                        .abs()
                        .to_f64()
                        <= 64.0 * eps
                );
                if k > 0 {
                    for ((p, q), &x) in previous.iter_mut().zip(&mut current).zip(&nodes) {
                        let next = T::TWO * x * *q - *p;
                        *p = *q;
                        *q = next;
                    }
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 37);
}
#[test]
fn generated_rows_and_polynomial_identities() {
    // Given O and X rows, when both types run, then every value and error meets its bound.
    replay::<f64>(include_str!("data/quad_weights.tsv"));
    replay::<f32>(include_str!("data/quad_weights_f32.tsv"));
}
