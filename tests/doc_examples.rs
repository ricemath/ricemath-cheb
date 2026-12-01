//! Runnable guide examples and a check that each page contains the tested body.

#[test]
fn chebyshev_points_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, chebyshev_points_first, chebyshev_points_second};
    use std::io::Write;
    // x has no unit; t is in the coordinate unit of [0, 4].
    let interval = Interval::new(0.0_f64, 4.0)?;
    let mut first = [0.0; 3];
    let mut second = [0.0; 3];
    chebyshev_points_first(&mut first)?;
    chebyshev_points_second(&mut second)?;
    let t = second.map(|x| interval.from_unit(x));
    assert_eq!(second, [-1.0, 0.0, 1.0]);
    writeln!(
        std::io::stdout(),
        "first x = {first:?}; second x = {second:?}; t = {t:?}"
    )?;
    Ok(())
}

#[test]
fn chebyshev_coefficients_from_values_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{coeffs_to_values, values_to_coeffs};
    use std::io::Write;
    // Dimensionless x^2 at the second-kind points -1, 0, 1.
    let values = [1.0_f32, 0.0, 1.0];
    let mut coeffs = [0.0; 3];
    let mut recovered = [0.0; 3];
    values_to_coeffs(&values, &mut coeffs)?;
    coeffs_to_values(&coeffs, &mut recovered)?;
    assert_eq!(coeffs, [0.5, 0.0, 0.5]);
    assert_eq!(recovered, values);
    writeln!(
        std::io::stdout(),
        "coeffs = {coeffs:?}; values = {recovered:?}"
    )?;
    Ok(())
}

#[test]
fn evaluate_chebyshev_series_clenshaw_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, eval_series, eval_series_on};
    use std::io::Write;
    // Dimensionless T_1 on [0, 4]; t uses the interval's coordinate unit.
    let interval = Interval::new(0.0_f64, 4.0)?;
    let coeffs = [0.0, 1.0];
    let t = 3.0;
    let y = eval_series_on(interval, &coeffs, t)?;
    assert_eq!(y, 0.5);
    assert_eq!(eval_series(&coeffs, interval.to_unit(t))?, y);
    writeln!(std::io::stdout(), "p({t}) = {y}")?;
    Ok(())
}

#[test]
fn barycentric_interpolation_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{barycentric_eval, barycentric_eval_first, chebyshev_points_first};
    use std::io::Write;
    // Dimensionless linear function f(x) = x on [-1, 1].
    let values = [-1.0_f64, 0.0, 1.0];
    let x = 0.5;
    let y = barycentric_eval(&values, x)?;
    let mut first = [0.0_f64; 3];
    chebyshev_points_first(&mut first)?;
    let y_first = barycentric_eval_first(&first, x)?;
    assert!((y - x).abs() <= f64::EPSILON);
    assert!((y_first - x).abs() <= f64::EPSILON);
    assert_eq!(barycentric_eval(&values, -1.0)?, -1.0);
    writeln!(
        std::io::stdout(),
        "second-kind p({x}) = {y}; first-kind p({x}) = {y_first}"
    )?;
    Ok(())
}

#[test]
fn guide_blocks_match_test_bodies() -> Result<(), Box<dyn core::error::Error>> {
    let pages = [
        (
            "chebyshev_points_block_1",
            include_str!("../docs/guide/chebyshev-points.md"),
        ),
        (
            "chebyshev_coefficients_from_values_block_1",
            include_str!("../docs/guide/chebyshev-coefficients-from-values.md"),
        ),
        (
            "evaluate_chebyshev_series_clenshaw_block_1",
            include_str!("../docs/guide/evaluate-chebyshev-series-clenshaw.md"),
        ),
        (
            "barycentric_interpolation_block_1",
            include_str!("../docs/guide/barycentric-interpolation.md"),
        ),
    ];
    for (name, page) in pages {
        let (_, function) = include_str!("doc_examples.rs")
            .split_once(&format!("fn {name}()"))
            .ok_or("test function missing")?;
        let (_, body) = function.split_once("{\n").ok_or("test body missing")?;
        let (body, _) = body.split_once("\n}").ok_or("test end missing")?;
        let expected = body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        let blocks = page.split("```rust\n").skip(1).collect::<Vec<_>>();
        assert_eq!(blocks.len(), 1, "{name}");
        let block = blocks
            .first()
            .ok_or("Rust block missing")?
            .split_once("\n```")
            .ok_or("Rust block end missing")?
            .0;
        assert_eq!(block, expected, "{name}");
    }
    Ok(())
}
