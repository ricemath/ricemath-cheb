//! Checks that README.md (the crates.io page) is written for users of the crate. Each README example
//! has a copy below. The test runs the copy, and compares its printed text with the block after it.
//! The tool that wrote this file made the examples from one list; no printed result was typed.

use std::cell::RefCell;

const README: &str = include_str!("../README.md");
const SOURCE: &str = include_str!("readme_for_users.rs");
const LIB: &str = include_str!("../src/lib.rs");

type Example = fn() -> Result<(), Box<dyn core::error::Error>>;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// The README examples print with `println!`. This copy of the macro keeps the text for the check.
macro_rules! println {
    ($($arg:tt)*) => {
        OUT.with(|out| {
            use core::fmt::Write as _;
            writeln!(out.borrow_mut(), $($arg)*).ok();
        })
    };
}

fn example_quick_ok() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
    // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
    let series = coeffs.get(..len).ok_or("length")?;
    let y = eval_series_on(iv, series, 1.5)?;
    let area = definite_integral(iv, series)?;
    println!("terms = {len}, p(1.5) = {y:.6}, area = {area:.6}");
    Ok(())
}

fn example_quick_error() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn_adaptive};
    // A tolerance of 2.0 is not between 0 and 1, so the call fails.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    match from_fn_adaptive(|t| t * t, iv, 2.0, &mut coeffs, &mut work) {
        Ok(len) => println!("terms = {len}"),
        Err(error) => println!("error: {error:?}"),
    }
    Ok(())
}

fn example_chebyshev_points_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::chebyshev_points_first;
    let mut x = [0.0_f64; 4];
    chebyshev_points_first(&mut x)?;
    println!("{x:.6?}");
    Ok(())
}

fn example_chebyshev_points_second() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::chebyshev_points_second;
    let mut x = [0.0_f64; 5];
    chebyshev_points_second(&mut x)?;
    println!("{x:.6?}");
    Ok(())
}

fn example_values_to_coeffs() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{chebyshev_points_second, values_to_coeffs};
    // Read f(x) = x^2 at 5 second-kind points, then find its series.
    let mut x = [0.0_f64; 5];
    chebyshev_points_second(&mut x)?;
    let values = x.map(|v| v * v);
    let mut coeffs = [0.0_f64; 5];
    values_to_coeffs(&values, &mut coeffs)?;
    println!("{coeffs:.6?}");
    Ok(())
}

fn example_coeffs_to_values() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::coeffs_to_values;
    // The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 second-kind points.
    let coeffs = [0.5_f32, 0.0, 0.5];
    let mut values = [0.0_f32; 3];
    coeffs_to_values(&coeffs, &mut values)?;
    println!("{values:.6?}");
    Ok(())
}

fn example_values_first_to_coeffs() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{chebyshev_points_first, values_first_to_coeffs};
    // Read f(x) = x^2 at 4 first-kind points, then find its series.
    let mut x = [0.0_f64; 4];
    chebyshev_points_first(&mut x)?;
    let values = x.map(|v| v * v);
    let mut coeffs = [0.0_f64; 4];
    values_first_to_coeffs(&values, &mut coeffs)?;
    println!("{coeffs:.6?}");
    Ok(())
}

fn example_coeffs_to_values_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::coeffs_to_values_first;
    // The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 first-kind points.
    let coeffs = [0.5_f64, 0.0, 0.5];
    let mut values = [0.0_f64; 3];
    coeffs_to_values_first(&coeffs, &mut values)?;
    println!("{values:.6?}");
    Ok(())
}

fn example_eval_series() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::eval_series;
    // p(x) = 1 + 2 T_1(x) + 3 T_2(x)
    let coeffs = [1.0_f64, 2.0, 3.0];
    let y = eval_series(&coeffs, 0.5)?;
    println!("p(0.5) = {y}");
    Ok(())
}

fn example_eval_series_on() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, eval_series_on};
    // The same series on [0, 4]. The point t = 3 maps to x = 0.5.
    let interval = Interval::new(0.0_f64, 4.0)?;
    let coeffs = [1.0_f64, 2.0, 3.0];
    let y = eval_series_on(interval, &coeffs, 3.0)?;
    println!("p(3) = {y}");
    Ok(())
}

fn example_barycentric_weights_second() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::barycentric_weights_second;
    let mut w = [0.0_f64; 5];
    barycentric_weights_second(&mut w)?;
    println!("{w:?}");
    Ok(())
}

fn example_barycentric_weights_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::barycentric_weights_first;
    let mut w = [0.0_f64; 4];
    barycentric_weights_first(&mut w)?;
    println!("{w:.6?}");
    Ok(())
}

fn example_barycentric_eval() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{barycentric_eval, chebyshev_points_second};
    // Read f(x) = x^3 at 5 second-kind points, then read it at x = 0.3.
    let mut x = [0.0_f64; 5];
    chebyshev_points_second(&mut x)?;
    let values = x.map(|v| v * v * v);
    let y = barycentric_eval(&values, 0.3)?;
    println!("f(0.3) = {y:.6}");
    Ok(())
}

fn example_barycentric_eval_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{barycentric_eval_first, chebyshev_points_first};
    // Read f(x) = x^3 at 5 first-kind points, then read it at x = 0.3.
    let mut x = [0.0_f64; 5];
    chebyshev_points_first(&mut x)?;
    let values = x.map(|v| v * v * v);
    let y = barycentric_eval_first(&values, 0.3)?;
    println!("f(0.3) = {y:.6}");
    Ok(())
}

fn example_from_fn() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn};
    // Build a series with 5 terms for f(t) = t^2 on [0, 2].
    let interval = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 5];
    let mut work = [0.0_f64; 5];
    from_fn(|t| t * t, interval, &mut coeffs, &mut work)?;
    println!("{coeffs:.6?}");
    Ok(())
}

fn example_from_fn_adaptive() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn_adaptive};
    // Fit f(t) = sin(3 t) on [0, 1] to a tolerance of 1e-10.
    let interval = Interval::new(0.0_f64, 1.0)?;
    let mut coeffs = [0.0_f64; 65];
    let mut work = [0.0_f64; 65];
    let len = from_fn_adaptive(|t| (3.0 * t).sin(), interval, 1e-10, &mut coeffs, &mut work)?;
    println!("terms = {len}");
    Ok(())
}

fn example_derivative() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, derivative};
    let interval = Interval::new(0.0_f64, 2.0)?;
    let coeffs = [1.0_f64, 2.0, 3.0];
    let mut slope = [0.0_f64; 3];
    derivative(interval, &coeffs, &mut slope)?;
    println!("{slope:.6?}");
    Ok(())
}

fn example_integral() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, integral};
    let interval = Interval::new(0.0_f64, 2.0)?;
    let coeffs = [1.0_f64, 2.0, 3.0];
    let mut area = [0.0_f64; 4];
    integral(interval, &coeffs, &mut area)?;
    println!("{area:.6?}");
    Ok(())
}

fn example_definite_integral() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral};
    let interval = Interval::new(0.0_f64, 2.0)?;
    let coeffs = [1.0_f64, 2.0, 3.0];
    let area = definite_integral(interval, &coeffs)?;
    println!("area = {area:.6}");
    Ok(())
}

fn example_series_add() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::series_add;
    let a = [1.0_f64, 2.0, 3.0];
    let b = [4.0_f64, 5.0];
    let mut sum = [0.0_f64; 3];
    series_add(&a, &b, &mut sum)?;
    println!("{sum:?}");
    Ok(())
}

fn example_series_multiply() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::series_multiply;
    // (1 + T_1) times (1 + T_1)
    let a = [1.0_f64, 1.0];
    let b = [1.0_f64, 1.0];
    let mut product = [0.0_f64; 3];
    series_multiply(&a, &b, &mut product)?;
    println!("{product:?}");
    Ok(())
}

fn example_hessenberg_eigenvalues() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::hessenberg_eigenvalues;
    // A 3 by 3 table, row by row. It has zeros below the first lower diagonal.
    let mut h = [2.0_f64, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 4.0];
    let mut re = [0.0_f64; 3];
    let mut im = [0.0_f64; 3];
    hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im)?;
    println!("re = {re:.6?}, im = {im:.6?}");
    Ok(())
}

fn example_roots() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn, roots};
    // Find where f(t) = t^2 - 2 is zero on [0, 2].
    let interval = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 3];
    let mut work = [0.0_f64; 3];
    from_fn(|t| t * t - 2.0, interval, &mut coeffs, &mut work)?;
    let mut found = [0.0_f64; 2];
    let mut work = [0.0_f64; 8];
    let count = roots(interval, &coeffs, &mut found, &mut work)?;
    println!("{count} root: {:.6?}", &found[..count]);
    Ok(())
}

const EXAMPLES: [(&str, Example); 23] = [
    ("quick_ok", example_quick_ok),
    ("quick_error", example_quick_error),
    ("chebyshev_points_first", example_chebyshev_points_first),
    ("chebyshev_points_second", example_chebyshev_points_second),
    ("values_to_coeffs", example_values_to_coeffs),
    ("coeffs_to_values", example_coeffs_to_values),
    ("values_first_to_coeffs", example_values_first_to_coeffs),
    ("coeffs_to_values_first", example_coeffs_to_values_first),
    ("eval_series", example_eval_series),
    ("eval_series_on", example_eval_series_on),
    ("barycentric_weights_second", example_barycentric_weights_second),
    ("barycentric_weights_first", example_barycentric_weights_first),
    ("barycentric_eval", example_barycentric_eval),
    ("barycentric_eval_first", example_barycentric_eval_first),
    ("from_fn", example_from_fn),
    ("from_fn_adaptive", example_from_fn_adaptive),
    ("derivative", example_derivative),
    ("integral", example_integral),
    ("definite_integral", example_definite_integral),
    ("series_add", example_series_add),
    ("series_multiply", example_series_multiply),
    ("hessenberg_eigenvalues", example_hessenberg_eigenvalues),
    ("roots", example_roots),
];

#[test]
fn dump_outputs() -> TestResult {
    let mut text = String::from("{");
    for (name, run) in EXAMPLES {
        OUT.with(|out| out.borrow_mut().clear());
        run()?;
        let got = OUT.with(|out| out.borrow().clone());
        text.push_str(&format!("{:?}: {:?},", name, got));
    }
    text.push_str("\"end\": \"\"}");
    std::fs::write("docs/worker-notes/gen/outputs.json", text)?;
    Ok(())
}

type TestResult = Result<(), Box<dyn core::error::Error>>;

/// Returns the byte offset of the heading line `heading` in the README.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

/// Returns the names of the public functions that `src/lib.rs` re-exports at the crate root.
fn crate_functions() -> Vec<String> {
    let mut names = Vec::new();
    for statement in LIB.split(';') {
        let Some((_, rest)) = statement.trim().strip_prefix("pub use ").and_then(|s| s.split_once("::")) else {
            continue;
        };
        for name in rest.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            if name.starts_with(|c: char| c.is_lowercase()) {
                names.push(name.to_string());
            }
        }
    }
    names
}

fn function_names() -> impl Iterator<Item = &'static str> {
    EXAMPLES.iter().map(|(name, _)| *name).filter(|name| !name.starts_with("quick_"))
}

/// Returns the text of the section that starts with the heading line `heading`.
fn section(heading: &str) -> Option<&'static str> {
    let at = heading_at(heading)?;
    let rest = README.get(at + heading.len()..)?;
    let end = rest.find("\n### ").into_iter().chain(rest.find("\n## ")).min().unwrap_or(rest.len());
    rest.get(..end)
}

#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-cheb"));
}

#[test]
fn languages_line_and_description_come_before_install() -> TestResult {
    let mut lines = README.lines().skip(1).filter(|line| !line.trim().is_empty());
    let languages = lines.next().ok_or("no Languages line")?;
    assert!(languages.starts_with("**Languages:** [Rust]("), "{languages}");
    let description = lines.next().ok_or("no description")?;
    assert!(!description.starts_with('#'), "{description}");
    assert!(description.contains("Chebyshev"), "{description}");
    let install = heading_at("## Install").ok_or("no Install")?;
    assert!(README.find(description).ok_or("description")? < install);
    Ok(())
}

#[test]
fn sections_come_in_order() -> TestResult {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_at(heading).ok_or(heading)?;
        assert!(last < at, "{heading} is out of order");
        last = at;
    }
    let install = section("## Install").ok_or("no Install")?;
    assert!(install.contains("cargo add ricemath-cheb"));
    assert!(install.contains("use ricemath_cheb::"));
    assert!(heading_at("## Other languages").is_none());
    Ok(())
}

#[test]
fn release_notes_have_dates_and_the_footer_is_present() -> TestResult {
    let notes = section("## Release notes").ok_or("no Release notes")?;
    let new = notes.find("0.1.1 (2026-12-08)").ok_or("no 0.1.1 date")?;
    let old = notes.find("0.1.0 (2026-12-07)").ok_or("no 0.1.0 date")?;
    assert!(new < old, "newest first");
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    Ok(())
}

#[test]
fn no_repository_work_text() {
    let banned = [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ];
    for text in banned {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn links_are_absolute_or_inside_the_page() {
    for page in README.split("](").skip(1) {
        let target = page.split(')').next().unwrap_or("");
        let ok = target.starts_with("https://github.com/ricemath/ricemath-cheb/blob/main/")
            || target.starts_with('#')
            || target.starts_with("https://justanyone.com")
            || target.starts_with("https://github.com/ricemath/ricemath-cheb/issues");
        assert!(ok, "link {target:?}");
    }
}

#[test]
fn each_function_has_a_full_section() -> TestResult {
    let mut found: Vec<&str> = function_names().collect();
    let mut exported = crate_functions();
    found.sort_unstable();
    exported.sort_unstable();
    assert_eq!(found, exported, "the examples and the crate functions differ");
    let parts = [
        "- **In plain words:** ",
        "- **Call:**",
        "- **Inputs:**",
        "- **Result:**",
        "- **Errors:**",
        "- **Example:**",
        "- **Method:** ",
    ];
    for name in function_names() {
        let text = section(&format!("### `{name}`")).ok_or(name)?;
        let mut last = 0;
        for part in parts {
            let at = text.find(part).ok_or_else(|| format!("{name}: no {part}"))?;
            assert!(last <= at, "{name}: {part} is out of order");
            last = at;
        }
        assert!(text.contains(&format!("pub fn {name}")), "{name}: no signature");
        assert!(README.contains(&format!("](#{name})")), "{name}: no index link");
    }
    Ok(())
}

/// Returns each Rust block of the README, with the text block that follows it.
fn blocks() -> Result<Vec<(&'static str, &'static str)>, Box<dyn core::error::Error>> {
    let mut found = Vec::new();
    for piece in README.split("```rust\n").skip(1) {
        let (code, rest) = piece.split_once("\n```").ok_or("Rust block end missing")?;
        let rest = rest.strip_prefix("\n\nPrinted result:\n\n```text\n").ok_or("no printed result")?;
        let (printed, _) = rest.split_once("\n```").ok_or("text block end missing")?;
        found.push((code, printed));
    }
    Ok(found)
}

/// Returns the body of the copy `example_<name>`, without its indent.
fn copy_body(name: &str) -> Result<String, Box<dyn core::error::Error>> {
    let (_, function) = SOURCE.split_once(&format!("fn example_{name}()")).ok_or("copy missing")?;
    let (_, body) = function.split_once("{\n").ok_or("body missing")?;
    let (body, _) = body.split_once("\n    Ok(())\n}").ok_or("end missing")?;
    Ok(body.lines().map(|line| line.strip_prefix("    ").unwrap_or(line)).collect::<Vec<_>>().join("\n"))
}

#[test]
fn readme_examples_run_and_print_the_shown_result() -> TestResult {
    let blocks = blocks()?;
    assert_eq!(blocks.len(), EXAMPLES.len(), "each README Rust block needs a copy here");
    for ((code, printed), (name, run)) in blocks.into_iter().zip(EXAMPLES) {
        let body = copy_body(name)?;
        let program = format!(
            "fn main() -> Result<(), Box<dyn core::error::Error>> {{\n{}\n    Ok(())\n}}",
            body.lines().map(|line| if line.is_empty() { String::new() } else { format!("    {line}") }).collect::<Vec<_>>().join("\n")
        );
        assert!(code == body || code == program, "{name}: the README block differs from its copy");
        OUT.with(|out| out.borrow_mut().clear());
        run()?;
        let got = OUT.with(|out| out.borrow().clone());
        assert_eq!(got.trim_end(), printed, "{name}: the printed result differs\nEXAMPLE {name}\n{got}END");
    }
    Ok(())
}
