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
fn approximate_function_adaptive_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, eval_series_on, from_fn, from_fn_adaptive};
    use std::io::Write;
    // Dimensionless f(t) = t^2 on [0, 2].
    let interval = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0; 33];
    let mut work = [0.0; 33];
    let len = from_fn_adaptive(|t| t * t, interval, 1e-12, &mut coeffs, &mut work)?;
    let series = coeffs.get(..len).ok_or("length")?;
    let y = eval_series_on(interval, series, 1.5)?;
    assert_eq!(len, 3);
    assert!((y - 2.25).abs() < 1e-12);
    let mut fixed = [0.0; 3];
    from_fn(|t| t * t, interval, &mut fixed, &mut work)?;
    assert!((eval_series_on(interval, &fixed, 1.5)? - 2.25).abs() < 1e-12);
    writeln!(std::io::stdout(), "length = {len}; p(1.5) = {y}")?;
    Ok(())
}

#[test]
fn derivative_and_integral_of_series_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral, derivative, integral};
    use std::io::Write;
    // Dimensionless p(t) = t on [0, 4].
    let interval = Interval::new(0.0_f64, 4.0)?;
    let coeffs = [2.0, 2.0];
    let mut slope = [0.0; 2];
    let mut anti = [0.0; 3];
    derivative(interval, &coeffs, &mut slope)?;
    integral(interval, &coeffs, &mut anti)?;
    let area = definite_integral(interval, &coeffs)?;
    assert_eq!(slope, [1.0, 0.0]);
    assert_eq!(anti, [3.0, 4.0, 1.0]);
    assert_eq!(area, 8.0);
    writeln!(
        std::io::stdout(),
        "derivative = {slope:?}; integral = {anti:?}; area = {area}"
    )?;
    Ok(())
}

#[test]
fn add_and_multiply_series_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{series_add, series_multiply};
    use std::io::Write;
    // Dimensionless a = 1 + x and b = x.
    let a = [1.0_f64, 1.0];
    let b = [0.0, 1.0];
    let mut sum = [0.0; 2];
    let mut product = [0.0; 3];
    series_add(&a, &b, &mut sum)?;
    series_multiply(&a, &b, &mut product)?;
    assert_eq!(sum, [1.0, 2.0]);
    assert_eq!(product, [0.5, 1.0, 0.5]);
    writeln!(std::io::stdout(), "sum = {sum:?}; product = {product:?}")?;
    Ok(())
}

#[test]
fn real_roots_of_series_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, roots};
    use std::io::Write;
    // Dimensionless x^2 - 1/4 mapped to [0, 4]; the roots are t = 1 and t = 3.
    let interval = Interval::new(0.0_f64, 4.0)?;
    let coeffs = [0.25, 0.0, 0.5];
    let mut out = [0.0; 2];
    let mut work = [0.0; 8]; // d * d + 2 * d for degree d = 2
    let count = roots(interval, &coeffs, &mut out, &mut work)?;
    let found = out.get(..count).ok_or("count")?;
    assert_eq!(count, 2);
    for (root, expected) in found.iter().zip([1.0, 3.0]) {
        assert!((root - expected).abs() < 1e-12);
    }
    writeln!(std::io::stdout(), "roots = {found:?}")?;
    Ok(())
}

/// Returns the targets of the inline Markdown links of `page`.
fn link_targets(page: &str) -> impl Iterator<Item = &str> {
    page.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
}

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        pages.push(entry?.path());
    }
    for path in pages {
        let folder = path.parent().ok_or("page has no folder")?;
        for target in link_targets(&std::fs::read_to_string(&path)?) {
            if target.starts_with("https://") || target.starts_with("http://") {
                continue;
            }
            let file = target.split('#').next().unwrap_or(target);
            assert!(
                file.is_empty() || folder.join(file).is_file(),
                "{}: broken link {target}",
                path.display()
            );
        }
    }
    Ok(())
}

#[test]
fn guide_index_lists_every_page() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let (listed, questions) = index
        .split_once("## Which function do I need?")
        .ok_or("question map missing")?;
    for target in link_targets(include_str!("../README.md")) {
        if let Some(page) = target.strip_prefix("docs/guide/") {
            assert!(link_targets(listed).any(|link| link == page), "{page}");
            assert!(link_targets(questions).any(|link| link == page), "{page}");
        }
    }
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let name = entry?.file_name();
        let name = name.to_str().ok_or("page name")?;
        assert!(
            name == "index.md" || link_targets(listed).any(|link| link == name),
            "{name}"
        );
    }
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
        (
            "approximate_function_adaptive_block_1",
            include_str!("../docs/guide/approximate-function-adaptive.md"),
        ),
        (
            "derivative_and_integral_of_series_block_1",
            include_str!("../docs/guide/derivative-and-integral-of-series.md"),
        ),
        (
            "add_and_multiply_series_block_1",
            include_str!("../docs/guide/add-and-multiply-series.md"),
        ),
        (
            "real_roots_of_series_block_1",
            include_str!("../docs/guide/real-roots-of-series.md"),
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
