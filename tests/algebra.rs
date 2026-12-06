//! The sum and the product of two Chebyshev series against `algebra.tsv` and its f32 twin
//! (route O; route S is checked by the generator), and the product of the values (route P).

mod common;

use ricemath_cheb::algebra::{series_add, series_multiply};
use ricemath_cheb::clenshaw::eval_series;

#[test]
fn series_add_replays_the_fixtures() {
    assert_eq!(common::planned::replay_add::<f64, _>(series_add), 6);
    assert_eq!(common::planned::replay_add::<f32, _>(series_add), 6);
}

#[test]
fn series_multiply_replays_the_fixtures() {
    assert_eq!(
        common::planned::replay_multiply::<f64, _>(series_multiply),
        22
    );
    assert_eq!(
        common::planned::replay_multiply::<f32, _>(series_multiply),
        22
    );
}

/// Route P: the full product, evaluated, equals the product of the two series.
#[test]
fn product_matches_the_product_of_the_values() {
    let a = [1.0_f64, 0.5, -0.25];
    let b = [0.0_f64, 2.0, 0.0, 1.0];
    let mut p = [0.0_f64; 6];
    series_multiply(&a, &b, &mut p).unwrap();
    let tol = 64.0 * f64::EPSILON;
    for k in 0..21 {
        let x = -1.0 + 2.0 * f64::from(k) / 20.0;
        let left = eval_series(&p, x).unwrap();
        let right = eval_series(&a, x).unwrap() * eval_series(&b, x).unwrap();
        assert!((left - right).abs() <= tol, "x = {x}: {left} vs {right}");
    }
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}
