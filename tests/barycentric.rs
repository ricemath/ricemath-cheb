//! Replay the barycentric weights and interpolants for both point kinds and float types.
mod common;

use ricemath_cheb::barycentric::{
    barycentric_eval, barycentric_eval_first, barycentric_weights_first, barycentric_weights_second,
};
use ricemath_cheb::Float;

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
