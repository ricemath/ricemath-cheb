//! debug
use ricemath_cheb::remez::MinimaxOptions;
use ricemath_cheb::{minimax, minimax_work_len};
#[test]
fn dbg() {
    for n in 1..13usize {
        let mut c = vec![0.0; n + 1];
        let mut w = vec![0.0; minimax_work_len(n).unwrap()];
        let r = minimax(f64::exp, -1.0, 1.0, n, MinimaxOptions { tol: 1e-8, max_iter: 60 }, &mut c, &mut w);
        println!("exp {n}: {r:?}");
    }
    for n in 0..9usize {
        let mut c = vec![0.0; n + 1];
        let mut w = vec![0.0; minimax_work_len(n).unwrap()];
        let p = (n+1) as i32;
        let r = minimax(|x: f64| x.powi(p), -1.0, 1.0, n, MinimaxOptions { tol: 1e-8, max_iter: 60 }, &mut c, &mut w);
        println!("mono {n}: {r:?}");
    }
    let mut c = vec![0.0; 3];
    let mut w = vec![0.0; 40];
    println!("abs {:?}", minimax(f64::abs, -1.0, 1.0, 2, MinimaxOptions { tol: 1e-9, max_iter: 60 }, &mut c, &mut w));
}
