//! Checks that README.md (the crates.io page) is written for users of the crate, and that each
//! README example runs and prints the result that the README shows after it.

use core::cell::RefCell;

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");
const BASE: &str = "https://github.com/ricemath/ricemath-cheb/blob/main/";

type Run = fn() -> Result<(), Box<dyn core::error::Error>>;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Appends one printed line to the capture buffer of this test thread.
fn say(args: core::fmt::Arguments<'_>) {
    OUT.with(|out| {
        let mut buffer = out.borrow_mut();
        buffer.push_str(&args.to_string());
        buffer.push('\n');
    });
}

// Inside this file `println!` writes to the capture buffer, so each example keeps the same text as
// the README block.
macro_rules! println {
    ($($arg:tt)*) => { crate::say(format_args!($($arg)*)) };
}

#[rustfmt::skip] // README lines are at most 72 characters
mod quick_result {
    use ricemath_cheb::{
        Interval, definite_integral, eval_series_on, from_fn_adaptive,
    };

    pub(crate) fn main() -> Result<(), Box<dyn core::error::Error>> {
        // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it
        // and integrate it.
        let iv = Interval::new(0.0_f64, 2.0)?;
        let mut coeffs = [0.0_f64; 33];
        let mut work = [0.0_f64; 33];
        let len =
            from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
        let series = coeffs.get(..len).ok_or("length")?;
        let y = eval_series_on(iv, series, 1.5)?;
        let area = definite_integral(iv, series)?;
        println!("p(1.5) = {y:.6}");
        println!("area = {area:.6}");
        Ok(())
    }
}

#[rustfmt::skip] // README lines are at most 72 characters
mod quick_error {
    use ricemath_cheb::{Error, Interval, from_fn_adaptive};

    pub(crate) fn main() -> Result<(), Box<dyn core::error::Error>> {
        let iv = Interval::unit();
        let mut coeffs = [0.0_f64; 33];
        let mut work = [0.0_f64; 33];
        // A tolerance of 2.0 is not allowed: it must be above 0 and
        // below 1.
        match from_fn_adaptive(|t| t, iv, 2.0, &mut coeffs, &mut work) {
            Ok(len) => println!("{len} coefficients"),
            Err(Error::InvalidInput { name, reason }) => {
                println!("bad input {name}: {reason}");
            }
            Err(other) => return Err(other.into()),
        }
        Ok(())
    }
}

fn example_chebyshev_points_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::chebyshev_points_first;
    let mut x = [0.0_f64; 4];
    chebyshev_points_first(&mut x)?;
    println!("{x:.4?}");
    Ok(())
}

fn example_chebyshev_points_second() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::chebyshev_points_second;
    let mut x = [0.0_f64; 5];
    chebyshev_points_second(&mut x)?;
    println!("{x:.4?}");
    Ok(())
}

fn example_values_to_coeffs() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::values_to_coeffs;
    // x^2 read at the second-kind points -1, 0 and 1.
    let values = [1.0_f64, 0.0, 1.0];
    let mut coeffs = [0.0_f64; 3];
    values_to_coeffs(&values, &mut coeffs)?;
    println!("{coeffs:?}");
    Ok(())
}

fn example_coeffs_to_values() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::coeffs_to_values;
    let coeffs = [0.5_f64, 0.0, 0.5];
    let mut values = [0.0_f64; 3];
    coeffs_to_values(&coeffs, &mut values)?;
    println!("{values:?}");
    Ok(())
}

fn example_values_first_to_coeffs() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{chebyshev_points_first, values_first_to_coeffs};
    let mut x = [0.0_f64; 3];
    chebyshev_points_first(&mut x)?;
    // x^2 read at the first-kind points.
    let values = x.map(|v| v * v);
    let mut coeffs = [0.0_f64; 3];
    values_first_to_coeffs(&values, &mut coeffs)?;
    println!("{coeffs:.6?}");
    Ok(())
}

fn example_coeffs_to_values_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::coeffs_to_values_first;
    let coeffs = [0.5_f64, 0.0, 0.5];
    let mut values = [0.0_f64; 3];
    coeffs_to_values_first(&coeffs, &mut values)?;
    println!("{values:.6?}");
    Ok(())
}

fn example_eval_series() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::eval_series;
    // p(x) = 0.5 + 0.5 T_2(x), which is x^2.
    let coeffs = [0.5_f64, 0.0, 0.5];
    let y = eval_series(&coeffs, 0.5)?;
    println!("p(0.5) = {y}");
    Ok(())
}

fn example_eval_series_on() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, eval_series_on};
    // p(t) = 2 + x on [0, 4], where x = (t - 2) / 2.
    let interval = Interval::new(0.0_f64, 4.0)?;
    let coeffs = [2.0_f64, 1.0];
    let y = eval_series_on(interval, &coeffs, 3.0)?;
    println!("p(3) = {y}");
    Ok(())
}

fn example_barycentric_weights_second() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::barycentric_weights_second;
    let mut w = [0.0_f64; 4];
    barycentric_weights_second(&mut w)?;
    println!("{w:?}");
    Ok(())
}

fn example_barycentric_weights_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::barycentric_weights_first;
    let mut w = [0.0_f64; 4];
    barycentric_weights_first(&mut w)?;
    println!("{w:.4?}");
    Ok(())
}

fn example_barycentric_eval() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::barycentric_eval;
    // x^2 read at the second-kind points -1, 0 and 1.
    let values = [1.0_f64, 0.0, 1.0];
    let y = barycentric_eval(&values, 0.5)?;
    println!("y = {y}");
    Ok(())
}

fn example_barycentric_eval_first() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{barycentric_eval_first, chebyshev_points_first};
    let mut x = [0.0_f64; 3];
    chebyshev_points_first(&mut x)?;
    // x^2 read at the first-kind points.
    let values = x.map(|v| v * v);
    let y = barycentric_eval_first(&values, 0.5)?;
    println!("y = {y:.6}");
    Ok(())
}

fn example_from_fn() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn};
    let interval = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 5];
    let mut work = [0.0_f64; 5];
    // f(t) = t^2 on [0, 2].
    from_fn(|t| t * t, interval, &mut coeffs, &mut work)?;
    println!("{coeffs:.6?}");
    Ok(())
}

#[rustfmt::skip] // README lines are at most 72 characters
fn example_from_fn_adaptive() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn_adaptive};
    let interval = Interval::new(0.0_f64, 3.0)?;
    let mut coeffs = [0.0_f64; 65];
    let mut work = [0.0_f64; 65];
    // f(t) = sin(t) on [0, 3], to 1e-10.
    let len = from_fn_adaptive(
        f64::sin,
        interval,
        1e-10,
        &mut coeffs,
        &mut work,
    )?;
    println!("{len} coefficients");
    Ok(())
}

fn example_derivative() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, derivative};
    // p(t) = (t - 1)^2 on [0, 2]. Its slope is 2 (t - 1).
    let interval = Interval::new(0.0_f64, 2.0)?;
    let coeffs = [0.5_f64, 0.0, 0.5];
    let mut out = [0.0_f64; 3];
    derivative(interval, &coeffs, &mut out)?;
    println!("{out:.6?}");
    Ok(())
}

fn example_integral() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, integral};
    let interval = Interval::new(0.0_f64, 2.0)?;
    // p(t) = (t - 1)^2 on [0, 2].
    let coeffs = [0.5_f64, 0.0, 0.5];
    let mut out = [0.0_f64; 4];
    integral(interval, &coeffs, &mut out)?;
    println!("{out:.6?}");
    Ok(())
}

fn example_definite_integral() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral};
    let interval = Interval::new(0.0_f64, 2.0)?;
    // p(t) = (t - 1)^2 on [0, 2].
    let coeffs = [0.5_f64, 0.0, 0.5];
    let area = definite_integral(interval, &coeffs)?;
    println!("area = {area:.6}");
    Ok(())
}

fn example_series_add() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::series_add;
    let a = [1.0_f64, 2.0, 3.0];
    let b = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 3];
    series_add(&a, &b, &mut out)?;
    println!("{out:?}");
    Ok(())
}

fn example_series_multiply() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::series_multiply;
    // (1 + x) times (1 + x).
    let a = [1.0_f64, 1.0];
    let b = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 3];
    series_multiply(&a, &b, &mut out)?;
    println!("{out:?}");
    Ok(())
}

fn example_roots() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, roots};
    // p(x) = x^2 - 0.25 on [-1, 1].
    let interval = Interval::unit();
    let coeffs = [0.25_f64, 0.0, 0.5];
    let mut out = [0.0_f64; 2];
    let mut work = [0.0_f64; 8];
    let count = roots(interval, &coeffs, &mut out, &mut work)?;
    println!("{count} roots: {:.6?}", out.get(..count).ok_or("count")?);
    Ok(())
}

fn example_hessenberg_eigenvalues() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::hessenberg_eigenvalues;
    // The matrix [[2, 1], [1, 2]] has the eigenvalues 1 and 3.
    let mut h = [2.0_f64, 1.0, 1.0, 2.0];
    let mut re = [0.0_f64; 2];
    let mut im = [0.0_f64; 2];
    hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im)?;
    println!("re = {re:.6?}, im = {im:.6?}");
    Ok(())
}

fn example_quick_result() -> Result<(), Box<dyn core::error::Error>> {
    quick_result::main()
}

fn example_quick_error() -> Result<(), Box<dyn core::error::Error>> {
    quick_error::main()
}

/// The examples in the order of the README. The first two are the quick start programs.
const EXAMPLES: &[(&str, Run)] = &[
    ("quick_result", example_quick_result),
    ("quick_error", example_quick_error),
    ("chebyshev_points_first", example_chebyshev_points_first),
    ("chebyshev_points_second", example_chebyshev_points_second),
    ("values_to_coeffs", example_values_to_coeffs),
    ("coeffs_to_values", example_coeffs_to_values),
    ("values_first_to_coeffs", example_values_first_to_coeffs),
    ("coeffs_to_values_first", example_coeffs_to_values_first),
    ("eval_series", example_eval_series),
    ("eval_series_on", example_eval_series_on),
    (
        "barycentric_weights_second",
        example_barycentric_weights_second,
    ),
    (
        "barycentric_weights_first",
        example_barycentric_weights_first,
    ),
    ("barycentric_eval", example_barycentric_eval),
    ("barycentric_eval_first", example_barycentric_eval_first),
    ("from_fn", example_from_fn),
    ("from_fn_adaptive", example_from_fn_adaptive),
    ("derivative", example_derivative),
    ("integral", example_integral),
    ("definite_integral", example_definite_integral),
    ("series_add", example_series_add),
    ("series_multiply", example_series_multiply),
    ("roots", example_roots),
    ("hessenberg_eigenvalues", example_hessenberg_eigenvalues),
];

/// Runs `run` and returns what it printed.
fn captured(run: Run) -> Result<String, Box<dyn core::error::Error>> {
    OUT.with(|out| out.borrow_mut().clear());
    run()?;
    Ok(OUT.with(|out| out.borrow().clone()))
}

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
fn public_functions() -> Vec<&'static str> {
    let mut names = Vec::new();
    for statement in LIB.split("pub use ").skip(1) {
        let statement = statement.split(';').next().unwrap_or("");
        let module = statement.split("::").next().unwrap_or("");
        if matches!(module, "error" | "float" | "interval") {
            continue;
        }
        for word in statement.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            let lower = word.chars().next().is_some_and(|c| c.is_ascii_lowercase());
            if lower && word != module {
                names.push(word);
            }
        }
    }
    names
}

#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-cheb"));
}

#[test]
fn languages_line_and_description_come_before_install() -> Result<(), Box<dyn core::error::Error>> {
    let install = heading_at("## Install").ok_or("no Install")?;
    let start = README.get(..install).ok_or("slice")?;
    let mut lines = start.lines().skip(1).filter(|line| !line.trim().is_empty());
    let languages = lines.next().unwrap_or("");
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let description = lines.next().unwrap_or("");
    assert!(!description.starts_with('#'), "{description}");
    assert!(description.contains("Chebyshev"), "{description}");
    Ok(())
}

#[test]
fn sections_come_in_order() -> Result<(), Box<dyn core::error::Error>> {
    let titles = [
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
    for title in titles {
        let at = heading_at(title).ok_or(title)?;
        assert!(last < at, "{title} is out of order");
        last = at;
    }
    assert!(heading_at("## Other languages").is_none());
    let install = heading_at("## Install").ok_or("no Install")?;
    let quick = heading_at("## Quick start").ok_or("no Quick start")?;
    let text = README.get(install..quick).ok_or("slice")?;
    assert!(text.contains("cargo add ricemath-cheb"));
    assert!(text.contains("use ricemath_cheb::"));
    let footer = README.rfind("<!-- user-page -->").ok_or("no footer mark")?;
    let help = heading_at("## Help").ok_or("no Help")?;
    assert!(help < footer);
    Ok(())
}

#[test]
fn each_function_has_a_full_section() -> Result<(), Box<dyn core::error::Error>> {
    let names = public_functions();
    assert_eq!(names.len(), 20, "{names:?}");
    let functions = heading_at("## Functions").ok_or("no Functions")?;
    let errors = heading_at("## Errors").ok_or("no Errors")?;
    let part = README.get(functions..errors).ok_or("slice")?;
    let parts = [
        "- **In plain words:** ",
        "- **Call:**",
        "- **Inputs:**",
        "\n\n  - `",
        "- **Result:** ",
        "- **Errors:**",
        "- **Example:**",
        "- **Method:** ",
    ];
    for name in names {
        let header = format!("\n### `{name}`\n");
        let (_, rest) = part.split_once(&header).ok_or(header.clone())?;
        let body = rest.split("\n### ").next().unwrap_or(rest);
        let mut last = 0;
        for item in parts {
            let at = body.find(item).ok_or(format!("{name}: no {item}"))?;
            assert!(last <= at, "{name}: {item} is out of order");
            last = at;
        }
        assert!(
            part.contains(&format!("](#{name})")),
            "{name}: no link in the index"
        );
    }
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
        "not yet published",
        "fixture",
        "PLAN.md",
        "Other languages",
        "| Status |",
    ];
    for text in banned {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn release_notes_have_dates_and_the_footer_is_present() -> Result<(), Box<dyn core::error::Error>> {
    let notes = heading_at("## Release notes").ok_or("no Release notes")?;
    let help = heading_at("## Help").ok_or("no Help")?;
    let text = README.get(notes..help).ok_or("slice")?;
    let newest = text.find("### 0.1.2 (2026-12-14)").ok_or("no 0.1.2")?;
    let new = text.find("### 0.1.1 (2026-12-08)").ok_or("no 0.1.1")?;
    let first = text.find("### 0.1.0 (2026-12-07)").ok_or("no 0.1.0")?;
    assert!(newest < new, "newest release first");
    assert!(new < first, "newest release first");
    assert!(text.contains("CHANGELOG.md"));
    assert!(README.contains("**[justanyone.com](https://justanyone.com)**"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]"));
    assert!(README.contains("[Apache Licence 2.0]"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    Ok(())
}

#[test]
fn links_are_absolute_or_inside_the_page() {
    // The Languages line is fixed by tools/check_pages.py. Some targets exist only in the published tree.
    let body = README
        .lines()
        .filter(|line| !line.starts_with("**Languages:**"))
        .collect::<Vec<_>>()
        .join("\n");
    for target in body
        .split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
    {
        let target = target.0;
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
        if let Some(path) = target.strip_prefix(BASE) {
            let file = path.split('#').next().unwrap_or(path);
            let found = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            assert!(found.exists(), "{target}");
        }
    }
}

/// The README is shown in a narrow column: no wide table and no long Rust line.
#[test]
fn readme_fits_a_narrow_column() {
    let mut rust = false;
    for line in README.lines() {
        if let Some(language) = line.trim_start().strip_prefix("```") {
            rust = language == "rust";
        } else if rust {
            assert!(line.chars().count() <= 72, "long line: {line}");
        } else if line.trim_start().starts_with('|') {
            let columns = line.trim().matches('|').count().saturating_sub(1);
            assert!(columns < 4, "wide table: {line}");
        }
    }
}

/// Returns the pairs (Rust block, printed result) of the README, in order.
fn readme_pairs() -> Result<Vec<(&'static str, &'static str)>, Box<dyn core::error::Error>> {
    let mut pairs = Vec::new();
    let mut rest = README;
    while let Some((_, after)) = rest.split_once("```rust\n") {
        let (code, after) = after.split_once("\n```").ok_or("end of Rust block")?;
        rest = after;
        if let Some(printed) = after.strip_prefix("\n\nPrinted result:\n\n```text\n") {
            let (text, _) = printed.split_once("\n```").ok_or("end of text block")?;
            pairs.push((code, text));
        }
    }
    Ok(pairs)
}

/// Returns the lines of `text` without the four spaces of indent.
fn dedent(text: &str) -> String {
    text.lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns the source text of the example `name` in the form that the README shows.
fn source_of(name: &str) -> Result<String, Box<dyn core::error::Error>> {
    let this = include_str!("readme_for_users.rs");
    if name.starts_with("quick_") {
        let (_, module) = this
            .split_once(&format!("mod {name} {{\n"))
            .ok_or("module missing")?;
        let (body, _) = module.split_once("\n}\n").ok_or("module end missing")?;
        return Ok(dedent(body).replace("pub(crate) fn main", "fn main"));
    }
    let (_, function) = this
        .split_once(&format!("fn example_{name}()"))
        .ok_or("example function missing")?;
    let (_, body) = function.split_once("{\n").ok_or("body missing")?;
    let (body, _) = body.split_once("\n    Ok(())\n}").ok_or("end missing")?;
    Ok(dedent(body))
}

#[test]
fn readme_blocks_match_the_tested_examples() -> Result<(), Box<dyn core::error::Error>> {
    let pairs = readme_pairs()?;
    assert_eq!(
        pairs.len(),
        EXAMPLES.len(),
        "each README example needs a tested copy"
    );
    for ((name, _), (code, _)) in EXAMPLES.iter().zip(&pairs) {
        assert_eq!(*code, source_of(name)?, "{name}");
    }
    Ok(())
}

#[test]
fn each_example_runs_and_prints_the_result_in_the_readme() -> Result<(), Box<dyn core::error::Error>>
{
    let pairs = readme_pairs()?;
    for ((name, run), (_, printed)) in EXAMPLES.iter().zip(&pairs) {
        let got = captured(*run)?;
        assert_eq!(got.trim_end(), *printed, "{name}");
    }
    Ok(())
}
