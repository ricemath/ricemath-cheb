//! Worked examples of docs/pages/examples.md. Each test body is the Rust block of its example,
//! plus `assert` lines. The gate checks that the body matches the block and that the printed
//! line of the page is the same text that the test asserts.

fn example_block(page: &str, index: usize) -> Result<(&str, &str), Box<dyn core::error::Error>> {
    let rust = page
        .split("```rust\n")
        .nth(index + 1)
        .ok_or("rust block missing")?
        .split_once("\n```")
        .ok_or("rust block end missing")?
        .0;
    let text = page
        .split("```text\n")
        .nth(index + 1)
        .ok_or("text block missing")?
        .split_once("\n```")
        .ok_or("text block end missing")?
        .0;
    Ok((rust, text))
}

fn test_body(source: &str, name: &str) -> Result<String, Box<dyn core::error::Error>> {
    let (_, function) = source
        .split_once(&format!("fn {name}()"))
        .ok_or("test function missing")?;
    let (_, body) = function.split_once("{\n").ok_or("test body missing")?;
    let (body, _) = body.split_once("\n}").ok_or("test end missing")?;
    Ok(body
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .filter(|line| !line.starts_with("assert") && *line != "Ok(())")
        .collect::<Vec<_>>()
        .join("\n"))
}

#[test]
fn worked_examples_page_matches_tests() -> Result<(), Box<dyn core::error::Error>> {
    // The crates.io package does not contain docs/pages/, so the page check runs only in the
    // repository. The examples below still run in the package.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/pages/examples.md");
    let Ok(page) = std::fs::read_to_string(path) else {
        return Ok(());
    };
    let page = page.as_str();
    let source = include_str!("worked_examples.rs");
    for (index, name) in [
        "worked_example_beam_load",
        "worked_example_flow_readings",
        "worked_example_zero_crossings",
    ]
    .into_iter()
    .enumerate()
    {
        let (rust, text) = example_block(page, index)?;
        let rust: String = rust
            .lines()
            .filter(|line| !line.starts_with("# "))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(rust, test_body(source, name)?, "{name}");
        assert!(
            source.contains(&format!("\"{text}\"")),
            "printed result of {name} is not asserted: {text}"
        );
    }
    Ok(())
}

#[test]
fn worked_example_beam_load() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral};
    let span = Interval::new(0.0_f64, 4.0)?;
    let load = [2.0, 2.0];
    let total = definite_integral(span, &load)?;
    let line = format!("total load {total:.1} kN");
    println!("{line}");
    assert_eq!(line, "total load 8.0 kN");
    Ok(())
}

#[test]
fn worked_example_flow_readings() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, chebyshev_points_second, eval_series_on, values_to_coeffs};
    let window = Interval::new(0.0_f64, 2.0)?;
    let mut x = [0.0; 3];
    chebyshev_points_second(&mut x)?;
    let minutes = x.map(|x| window.from_unit(x));
    let flow = minutes.map(|t| t * t);
    let mut coeffs = [0.0; 3];
    values_to_coeffs(&flow, &mut coeffs)?;
    let at = eval_series_on(window, &coeffs, 1.5)?;
    let line = format!("flow at 1.5 min: {at:.2} L/min");
    println!("{line}");
    assert_eq!(line, "flow at 1.5 min: 2.25 L/min");
    Ok(())
}

#[test]
fn worked_example_zero_crossings() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, roots};
    let bar = Interval::new(0.0_f64, 4.0)?;
    let offset = [0.25, 0.0, 0.5];
    let mut out = [0.0; 2];
    let mut work = [0.0; 8];
    let count = roots(bar, &offset, &mut out, &mut work)?;
    let found = out.get(..count).ok_or("count")?;
    let places: Vec<String> = found.iter().map(|r| format!("{r:.2} m")).collect();
    let line = format!("{count} zero crossings at {}", places.join(" and "));
    println!("{line}");
    assert_eq!(line, "2 zero crossings at 1.00 m and 3.00 m");
    Ok(())
}
