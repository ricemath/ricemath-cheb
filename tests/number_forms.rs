//! Given exact inputs, when a ratio form runs, then it keeps the plain result bits.

use ricemath_cheb::{Error, Fraction, Interval};
use std::fs;
use std::path::Path;

#[test]
fn each_assigned_list_has_complete_forms_and_reasons() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("SKIP: docs/number-forms/ is absent from the crate package");
        return;
    }
    for module in [
        "algebra",
        "barycentric",
        "calculus",
        "clenshaw",
        "construct",
        "eigen",
        "points",
        "remez",
        "roots",
        "transform",
        "uncertainty",
    ] {
        let text = fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {line}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "{module}: {line}");
            }
        }
    }
}

#[test]
fn ratios_and_both_integer_widths_keep_plain_result_bits() {
    use ricemath_cheb::{barycentric, calculus, clenshaw, uncertainty};
    let exact = [(1, 3), (-2, 5), (7, 11)];
    let plain = [1.0 / 3.0, -2.0 / 5.0, 7.0 / 11.0];
    let interval = Interval::new(-2.0, 3.0).unwrap();
    let mut work = [0.0; 3];
    for (ratio, ordinary) in [
        (
            barycentric::barycentric_eval_ratio(&exact, (1, 7), &mut work),
            barycentric::barycentric_eval(&plain, 1.0 / 7.0),
        ),
        (
            barycentric::barycentric_eval_first_ratio(&exact, (1, 7), &mut work),
            barycentric::barycentric_eval_first(&plain, 1.0 / 7.0),
        ),
        (
            barycentric::barycentric_derivative_ratio(&exact, (1, 7), &mut work),
            barycentric::barycentric_derivative(&plain, 1.0 / 7.0),
        ),
        (
            barycentric::barycentric_derivative_first_ratio(&exact, (1, 7), &mut work),
            barycentric::barycentric_derivative_first(&plain, 1.0 / 7.0),
        ),
        (
            calculus::definite_integral_ratio(interval, &exact, &mut work),
            calculus::definite_integral(interval, &plain),
        ),
        (
            calculus::derivative_at_ratio(interval, &exact, (1, 7), &mut work),
            calculus::derivative_at(interval, &plain, 1.0 / 7.0),
        ),
        (
            calculus::integral_between_ratio(interval, &exact, (-1, 3), (2, 3), &mut work),
            calculus::integral_between(interval, &plain, -1.0 / 3.0, 2.0 / 3.0),
        ),
        (
            clenshaw::eval_series_ratio(&exact, (1, 7), &mut work),
            clenshaw::eval_series(&plain, 1.0 / 7.0),
        ),
        (
            clenshaw::eval_series_on_ratio(interval, &exact, (1, 7), &mut work),
            clenshaw::eval_series_on(interval, &plain, 1.0 / 7.0),
        ),
    ] {
        assert_eq!(ratio.unwrap().to_bits(), ordinary.unwrap().to_bits());
    }
    let ratio = uncertainty::amplitude_phase_ratio((1, 3), 0_i32, (2, 5), 0_i64).unwrap();
    let ordinary = uncertainty::amplitude_phase(1.0 / 3.0, 0.0, 2.0 / 5.0, 0.0).unwrap();
    assert_eq!(
        [ratio.0, ratio.1, ratio.2, ratio.3].map(f64::to_bits),
        [ordinary.0, ordinary.1, ordinary.2, ordinary.3].map(f64::to_bits)
    );
    let fraction = Fraction::new(1, 3).unwrap();
    assert_eq!(
        ricemath_cheb::eval_series_ratio(&[fraction], 0_i32, &mut work)
            .unwrap()
            .to_bits(),
        (1.0_f64 / 3.0).to_bits()
    );
    assert_eq!(
        ricemath_cheb::eval_series_ratio(&[2_i32, -3], 1_i64, &mut work)
            .unwrap()
            .to_bits(),
        (-1.0_f64).to_bits()
    );
    assert_eq!(
        ricemath_cheb::eval_series_ratio(&[2_i64, -3], 1_i32, &mut work)
            .unwrap()
            .to_bits(),
        (-1.0_f64).to_bits()
    );
}

#[test]
fn invalid_exact_inputs_and_short_scratch_return_errors() {
    let mut work = [0.0; 2];
    for (coeffs, x) in [([(1, 0)], (0, 1)), ([(1, 1)], (1, 0))] {
        assert!(matches!(
            ricemath_cheb::eval_series_ratio(&coeffs, x, &mut work),
            Err(Error::InvalidInput { .. })
        ));
    }
    assert!(matches!(
        ricemath_cheb::eval_series_ratio(&[1_i32], 0_i32, &mut []),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        ricemath_cheb::eval_series_ratio(&[1_i64], 9_007_199_254_740_993_i64, &mut work),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert_eq!(
        ricemath_cheb::eval_series_ratio(&[9_007_199_254_740_992_i64], 0_i32, &mut work)
            .unwrap()
            .to_bits(),
        9_007_199_254_740_992.0_f64.to_bits()
    );
}
