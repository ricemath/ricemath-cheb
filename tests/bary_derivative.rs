//! Derivatives from samples: oracle, coarse numpy check, and polynomial properties.
use ricemath_cheb::barycentric::{barycentric_derivative, barycentric_derivative_first};
use ricemath_cheb::{Error, Float, MAX_LEN, chebyshev_points_first, chebyshev_points_second};

fn eval<T: Float>(first: bool, y: &[T], x: T) -> Result<T, Error> {
    if first { barycentric_derivative_first(y, x) } else { barycentric_derivative(y, x) }
}
fn points<T: Float>(first: bool, n: usize) -> Vec<T> {
    let mut p = vec![T::ZERO; n];
    if first { chebyshev_points_first(&mut p) } else { chebyshev_points_second(&mut p) }.unwrap();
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
