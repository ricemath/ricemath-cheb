//! Replay the barycentric weights and interpolants for both point kinds and float types.
mod common;

use ricemath_cheb::Float;
use ricemath_cheb::barycentric::{
    barycentric_eval, barycentric_eval_first, barycentric_weights_first, barycentric_weights_second,
};

fn replay<T: Float>() {
    assert_eq!(
        common::planned::replay_weights::<T, _>("second", barycentric_weights_second),
        16
    );
    assert_eq!(
        common::planned::replay_weights::<T, _>("first", barycentric_weights_first),
        16
    );
    assert_eq!(
        common::planned::replay_barycentric::<T, _>("second", barycentric_eval),
        100
    );
    assert_eq!(
        common::planned::replay_barycentric::<T, _>("first", barycentric_eval_first),
        100
    );
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn check_validation<T: Float>(eval: impl Fn(&[T], T) -> Result<T, ricemath_cheb::Error>) {
    use ricemath_cheb::{Error, MAX_LEN};

    // Given invalid values and x, the values error must come first.
    assert_eq!(
        eval(&[], T::INFINITY),
        Err(Error::EmptySlice { name: "values" })
    );
    assert!(matches!(
        eval(&[T::INFINITY; MAX_LEN + 1], T::INFINITY),
        Err(Error::TooLarge { name: "values", .. })
    ));
    assert!(matches!(
        eval(&[T::INFINITY], T::INFINITY),
        Err(Error::InvalidInput { name: "values", .. })
    ));
    // A node match must not skip a later invalid value.
    assert!(matches!(
        eval(&[T::ONE, T::ONE, T::INFINITY], T::ZERO),
        Err(Error::InvalidInput { name: "values", .. })
    ));
    for x in [T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            eval(&[T::ONE], x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
}

#[test]
fn input_checks_precede_evaluation() {
    check_validation(barycentric_eval::<f64>);
    check_validation(barycentric_eval_first::<f64>);
    check_validation(barycentric_eval::<f32>);
    check_validation(barycentric_eval_first::<f32>);
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}
