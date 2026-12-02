//! Given generated rational rows, conversions meet their bounds in both float formats.
use ricemath_cheb::algebra::{
    series_from_monomial, series_multiply, series_multiply_x, series_to_monomial,
};
use ricemath_cheb::{Error, Float, MAX_LEN};

fn run<T: Float>(op: &str, a: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error> {
    match op {
        "series_multiply_x" => series_multiply_x(a, out),
        "series_from_monomial" => series_from_monomial(a, out),
        _ => series_to_monomial(a, out, work),
    }
}

fn numbers(s: &str) -> Vec<f64> {
    s.split(",").map(|v| v.parse().unwrap()).collect()
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with("#")) {
        let fields: Vec<_> = line.split("\t").collect();
        let [op, input, oracle, unit, k, ..] = fields.as_slice() else {
            panic!("bad row")
        };
        if *input == "error" {
            let a = if *oracle == "empty" {
                vec![]
            } else {
                vec![T::from_f64(f64::NAN)]
            };
            let mut out = [T::ONE; 2];
            let mut work = [T::ONE; 2];
            let error = run(op, &a, &mut out, &mut work).unwrap_err();
            assert!(format!("{error:?}").starts_with(unit));
            assert!(format!("{error:?}").contains(k));
            assert!(out.iter().chain(&work).all(|&x| x == T::ONE));
            continue;
        }
        let a: Vec<_> = numbers(input).into_iter().map(T::from_f64).collect();
        let expected = numbers(oracle);
        let units = numbers(unit);
        let coarse = numbers(fields.last().unwrap());
        let k: f64 = k.parse().unwrap();
        let mut out = vec![T::from_f64(f64::NAN); expected.len()];
        let mut work = vec![T::ONE; 2 * a.len() + 1];
        run(op, &a, &mut out, &mut work).unwrap();
        assert_eq!(work.last(), Some(&T::ONE));
        for (((actual, reference), unit), numpy) in out.iter().zip(expected).zip(units).zip(coarse)
        {
            assert!(
                (actual.to_f64() - reference).abs() <= k * unit,
                "{op}: {actual} vs {reference}"
            );
            assert!((actual.to_f64() - numpy).abs() <= k * unit + 1e-8 * (1.0 + numpy.abs()));
        }
        count += 1;
    }
    assert_eq!(count, 27);
}

#[test]
fn rational_and_numpy_rows() {
    replay::<f64>(include_str!("data/monomial.tsv"));
    replay::<f32>(include_str!("data/monomial_f32.tsv"));
}

#[test]
fn identities_and_integer_polynomials() {
    for n in 1..=21 {
        let mut c = vec![0.0_f64; n];
        *c.last_mut().unwrap() = 1.0;
        let mut a = vec![0.0; n];
        series_to_monomial(&c, &mut a, &mut vec![0.0; 2 * n]).unwrap();
        assert!(a.iter().all(|x| x.fract() == 0.0));
        let mut back = vec![0.0; n];
        series_from_monomial(&a, &mut back).unwrap();
        assert_eq!(back, c);
        let mut x = vec![0.0; n + 1];
        let mut product = vec![0.0; n + 1];
        series_multiply_x(&c, &mut x).unwrap();
        series_multiply(&c, &[0.0, 1.0], &mut product).unwrap();
        assert_eq!(x, product);
    }
}

#[test]
fn errors_precede_writes_and_work_check() {
    for op in [
        "series_multiply_x",
        "series_from_monomial",
        "series_to_monomial",
    ] {
        let mut out = [7.0_f64; 3];
        let mut work = [8.0; 1];
        assert!(matches!(
            run(op, &vec![f64::NAN; MAX_LEN + 1], &mut out, &mut work),
            Err(Error::TooLarge { .. })
        ));
        assert!(matches!(
            run(op, &[1.0], &mut out, &mut work),
            Err(Error::LengthMismatch { name: "out", .. })
        ));
        assert_eq!(out, [7.0; 3]);
        assert_eq!(work, [8.0]);
    }
    assert_eq!(
        series_to_monomial(&[1.0], &mut [7.0], &mut [8.0]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 2,
            found: 1
        })
    );
    series_multiply_x(&vec![0.0; MAX_LEN], &mut vec![0.0; MAX_LEN + 1]).unwrap();
}
