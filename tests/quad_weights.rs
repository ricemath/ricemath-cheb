//! Generated quadrature rows and polynomial identities.
use ricemath_cheb::calculus::{clenshaw_curtis_weights, definite_integral, fejer_weights};
use ricemath_cheb::{
    Error, Float, Interval, MAX_LEN, chebyshev_points_first, chebyshev_points_second, eval_series,
};
fn replay<T: Float>(data: &str) {
    let rows: Vec<_> = data.lines().filter(|s| !s.starts_with('#')).collect();
    assert_eq!(rows.len(), 37);
    for (row, line) in rows.iter().enumerate() {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        assert_eq!(
            n,
            match row {
                0..=32 => row + 1,
                33 => 64,
                34 => 129,
                35 => 0,
                _ => MAX_LEN + 1,
            }
        );
        let rules = [clenshaw_curtis_weights, fejer_weights];
        let points = [chebyshev_points_second, chebyshev_points_first];
        for (kind, rule) in rules.into_iter().enumerate() {
            let mut w = vec![T::INFINITY; n];
            let result = rule(&mut w);
            if n == 0 || n > MAX_LEN {
                let error = result.unwrap_err();
                assert!(matches!(
                    error,
                    Error::EmptySlice { name: "out" }
                        | Error::TooLarge {
                            name: "out",
                            value: 4098,
                            max: MAX_LEN
                        }
                ));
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
            for column in &f[2 + 2 * kind..4 + 2 * kind] {
                let expected: Vec<f64> = column.split(',').map(|x| x.parse().unwrap()).collect();
                assert_eq!(expected.len(), n);
                for (&a, b) in w.iter().zip(expected) {
                    assert!(
                        (a.to_f64() - b).abs() <= bound,
                        "n={n}, kind={kind}, {a:?}, {b}"
                    );
                }
            }
            // Given nodes, when weights run, then mass, symmetry and all modes below n hold.
            let eps = T::EPSILON.to_f64();
            let mass: f64 = w.iter().map(|x| x.to_f64()).sum();
            assert!((mass - 2.0).abs() <= 16.0 * eps * n as f64);
            for (&a, &b) in w.iter().zip(w.iter().rev()) {
                assert!((a - b).abs().to_f64() <= 4.0 * eps);
            }
            let mut nodes = vec![T::ZERO; n];
            points[kind](&mut nodes).unwrap();
            for k in 0..n {
                let mut c = vec![T::ZERO; n];
                c[k] = T::ONE;
                let sum = nodes
                    .iter()
                    .zip(&w)
                    .fold(T::ZERO, |s, (&x, &a)| s + a * eval_series(&c, x).unwrap());
                let exact = definite_integral(Interval::unit(), &c).unwrap();
                assert!((sum - exact).abs().to_f64() <= 64.0 * eps);
            }
        }
    }
}
#[test]
fn generated_rows_and_polynomial_identities() {
    // Given O and X rows, when both types run, then every value and error meets its bound.
    replay::<f64>(include_str!("data/quad_weights.tsv"));
    replay::<f32>(include_str!("data/quad_weights_f32.tsv"));
}
