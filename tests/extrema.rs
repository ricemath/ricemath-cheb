//! Extrema oracle replay and independent bounds on a grid.
use ricemath_cheb::{Interval, roots::series_extrema};

#[test]
fn constant_and_ties() {
    let mut work = [0.0; 32];
    assert_eq!(
        series_extrema(Interval::unit(), &[3.0_f64], &mut work),
        Ok([-1.0, 3.0, -1.0, 3.0])
    );
    assert_eq!(
        series_extrema(Interval::unit(), &[0.0_f64; 3], &mut work),
        Ok([-1.0, 0.0, -1.0, 0.0])
    );
    assert_eq!(
        series_extrema(Interval::unit(), &[0.0, 0.0, 1.0], &mut work),
        Ok([0.0, -1.0, -1.0, 1.0])
    );
}

fn replay<T: ricemath_cheb::Float>(data: &str) {
    use ricemath_cheb::{Error, eval_series_on};
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        count += 1;
        let f: Vec<_> = line.split('\t').collect();
        let number = |s: &str| T::from_f64(s.parse().unwrap());
        let iv = Interval::new(number(f[1]), number(f[2])).unwrap();
        let c: Vec<T> = f[3]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(number)
            .collect();
        let mut work = vec![T::ZERO; f[4].parse().unwrap()];
        let result = series_extrema(iv, &c, &mut work);
        if f[5].contains(':') {
            let (kind, name) = match result.unwrap_err() {
                Error::EmptySlice { name } => ("EmptySlice", name),
                Error::InvalidInput { name, .. } => ("InvalidInput", name),
                Error::TooLarge { name, .. } => ("TooLarge", name),
                Error::SliceTooShort {
                    name,
                    needed,
                    found,
                } => {
                    assert!(needed > found);
                    ("SliceTooShort", name)
                }
                other => panic!("unexpected {other:?}"),
            };
            assert_eq!(format!("{kind}:{name}"), f[5]);
            continue;
        }
        let got = result.unwrap();
        let vb = f[7].parse::<f64>().unwrap();
        for reference in [f[5], f[6]] {
            let expected: Vec<f64> = reference.split(',').map(|s| s.parse().unwrap()).collect();
            for j in [1, 3] {
                assert!(
                    (got[j].to_f64() - expected[j]).abs() <= vb,
                    "{line}: {got:?}"
                );
            }
            if f[9] == "True" {
                for j in [0, 2] {
                    assert!(
                        (got[j].to_f64() - expected[j]).abs() <= f[8].parse().unwrap(),
                        "{line}: {got:?}"
                    );
                }
            }
        }
        for i in 0..=1000 {
            let t = iv.a() + (iv.b() - iv.a()) * T::from_usize(i) / T::from_usize(1000);
            let y = eval_series_on(iv, &c, t).unwrap().to_f64();
            assert!(got[1].to_f64() - vb <= y && y <= got[3].to_f64() + vb);
        }
        let negative: Vec<_> = c.iter().map(|&x| -x).collect();
        let neg = series_extrema(iv, &negative, &mut work).unwrap();
        assert!((neg[1] + got[3]).abs().to_f64() <= vb);
        assert!((neg[3] + got[1]).abs().to_f64() <= vb);
        if iv == Interval::unit() && c.len() > 1 && c[..c.len() - 1].iter().all(|&x| x == T::ZERO) {
            for value in [got[1] + T::ONE, got[3] - T::ONE] {
                assert!(
                    value.abs() <= T::from_usize(16) * T::EPSILON,
                    "{line}: {got:?}, delta {value:?}"
                );
            }
        }
    }
    assert_eq!(count, 38);
}

#[test]
fn oracle_and_properties() {
    replay::<f64>(include_str!("data/extrema.tsv"));
    replay::<f32>(include_str!("data/extrema_f32.tsv"));
}
