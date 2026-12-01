//! Replay and edge tests for adaptive construction and its chopping rule.

mod common;

use ricemath_cheb::adaptive::from_fn_adaptive;

#[test]
fn replay_f64() {
    assert_eq!(
        common::planned::replay_adaptive::<f64>(&|f, iv, tol, c, w| {
            from_fn_adaptive(f, iv, tol, c, w)
        }),
        22
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::planned::replay_adaptive::<f32>(&|f, iv, tol, c, w| {
            from_fn_adaptive(f, iv, tol, c, w)
        }),
        19
    );
}
