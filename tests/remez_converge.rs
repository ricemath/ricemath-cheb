//! `minimax` converges for exp (degrees 1 to 12) and for `x^(n+1)` (degrees 0 to 8) with a tight
//! `tol`, and the levelled error is at most the measured error.
use ricemath_cheb::remez::MinimaxOptions;
use ricemath_cheb::{minimax, minimax_work_len};

#[test]
fn tight_tol_converges() {
    for n in 1..13_usize {
        let mut c = vec![0.0; n + 1];
        let mut w = vec![0.0; minimax_work_len(n).unwrap()];
        let o = MinimaxOptions {
            tol: 1e-8,
            max_iter: 60,
        };
        let r = minimax(f64::exp, -1.0, 1.0, n, o, &mut c, &mut w).unwrap();
        assert!(r.levelled_error <= r.max_error, "degree {n}: {r:?}");
        assert!(r.iterations <= 6, "degree {n}: {r:?}");
    }
    for n in 0..9_usize {
        let p = i32::try_from(n + 1).unwrap();
        let mut c = vec![0.0; n + 1];
        let mut w = vec![0.0; minimax_work_len(n).unwrap()];
        let o = MinimaxOptions {
            tol: 1e-8,
            max_iter: 60,
        };
        let r = minimax(|x: f64| x.powi(p), -1.0, 1.0, n, o, &mut c, &mut w).unwrap();
        assert!(r.iterations <= 2, "degree {n}: {r:?}");
    }
}
