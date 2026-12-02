//! Given generated rows, quotient and composition series meet their bounds in both formats.
use ricemath_cheb::algebra::series_multiply;
use ricemath_cheb::construct::{series_compose, series_quotient};
use ricemath_cheb::{Error, Float};

fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn run<T: Float>(op: &str, a: &[T], b: &[T], c: &mut [T], w: &mut [T]) -> Result<(), Error> {
    if op == "series_quotient" {
        series_quotient(a, b, c, w)
    } else {
        series_compose(a, b, c, w)
    }
}

fn replay<T: Float>(text: &str) {
    let (mut data, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = numbers(f[1]).into_iter().map(T::from_f64).collect();
        let b: Vec<T> = numbers(f[2]).into_iter().map(T::from_f64).collect();
        let n: usize = f[3].parse().unwrap();
        if f[4] == "error" {
            let mut c = vec![T::ONE; n];
            let mut w = vec![T::ONE; f[7].parse().unwrap()];
            let e = run(f[0], &a, &b, &mut c, &mut w).unwrap_err();
            assert!(format!("{e:?}").starts_with(f[5]), "{line}: {e:?}");
            assert!(
                format!("{e:?}").contains(&format!("name: {:?}", f[6])),
                "{line}: {e:?}"
            );
            assert!(c.iter().all(|&x| x == T::ONE));
            errors += 1;
            continue;
        }
        let (oracle, coarse) = (numbers(f[4]), numbers(f[5]));
        let unit: f64 = f[6].parse().unwrap();
        let k: f64 = f[7].parse().unwrap();
        let mut c = vec![T::from_f64(f64::NAN); n];
        let mut w = vec![T::ONE; 2 * n + 1];
        run(f[0], &a, &b, &mut c, &mut w).unwrap();
        assert_eq!(w[2 * n], T::ONE);
        for ((x, o), s) in c.iter().zip(oracle).zip(coarse) {
            assert!((x.to_f64() - o).abs() <= k * unit, "{line}: {x} vs {o}");
            assert!((o - s).abs() <= 1e-8 * (1.0 + o.abs()));
        }
        data += 1;
    }
    assert_eq!((data, errors), (40, 7));
}

#[test]
fn rows_in_both_formats() {
    replay::<f64>(include_str!("data/quotient_compose.tsv"));
    replay::<f32>(include_str!("data/quotient_compose_f32.tsv"));
}

fn t(m: usize) -> Vec<f64> {
    let mut v = vec![0.0; m + 1];
    v[m] = 1.0;
    v
}

#[test]
fn properties() {
    let eps = f64::EPSILON;
    for (m, k) in [(2, 3), (3, 2), (4, 4), (1, 5)] {
        let n = m * k + 4;
        let mut c = vec![0.0; n];
        series_compose(&t(m), &t(k), &mut c, &mut vec![0.0; 2 * n]).unwrap();
        for (i, x) in c.iter().enumerate() {
            let want = if i == m * k { 1.0 } else { 0.0 };
            assert!((x - want).abs() <= 64.0 * eps, "T{m} o T{k}: c[{i}] = {x}");
        }
    }
    let a = [0.3, -0.2, 0.5, 0.1];
    let n = 7;
    let mut c = vec![0.0; n];
    series_quotient(&a, &[1.0], &mut c, &mut vec![0.0; 2 * n]).unwrap();
    for (i, x) in c.iter().enumerate() {
        assert!((x - a.get(i).copied().unwrap_or(0.0)).abs() <= 64.0 * eps);
    }
    let (q, b) = ([0.5, 0.25, -0.5], [2.0, 0.25, -0.125]);
    let mut p = vec![0.0; 5];
    series_multiply(&q, &b, &mut p).unwrap();
    let n = 12;
    let mut c = vec![0.0; n];
    series_quotient(&p, &b, &mut c, &mut vec![0.0; 2 * n]).unwrap();
    let mut back = vec![0.0; n + 2];
    series_multiply(&c, &b, &mut back).unwrap();
    let scale: f64 = p.iter().map(|x| x.abs()).sum();
    for (i, x) in back.iter().enumerate() {
        assert!((x - p.get(i).copied().unwrap_or(0.0)).abs() <= 64.0 * eps * scale);
    }
    let f = [0.1, 0.2, -0.3, 0.4];
    let mut c = vec![0.0; 6];
    series_compose(&f, &[0.0, 1.0], &mut c, &mut [0.0; 12]).unwrap();
    for (i, x) in c.iter().enumerate() {
        assert!((x - f.get(i).copied().unwrap_or(0.0)).abs() <= 64.0 * eps);
    }
}
