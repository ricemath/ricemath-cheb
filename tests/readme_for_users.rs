//! Checks that README.md (the crates.io page) is written for users of the crate, and runs its example.

const README: &str = include_str!("../README.md");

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

#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-cheb"));
}

#[test]
fn introduction_describes_the_calculation() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    assert!(!intro.starts_with('#'), "{intro}");
    assert!(intro.contains("Chebyshev"), "{intro}");
}

#[test]
fn sections_come_in_order() -> Result<(), Box<dyn core::error::Error>> {
    let install = heading_at("## Install").ok_or("no Install")?;
    let example = heading_at("## Example").ok_or("no Example")?;
    let citations = heading_at("## Citations and licence").ok_or("no Citations and licence")?;
    assert!(install < example, "Install must come before Example");
    assert!(
        example < citations,
        "Example must come before Citations and licence"
    );
    if let Some(languages) = heading_at("## Other languages") {
        assert!(
            example < languages,
            "Other languages must come after Example"
        );
    }
    let install_text = README.get(install..example).ok_or("slice")?;
    assert!(install_text.contains("cargo add ricemath-cheb"));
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
fn each_language_has_a_header_status_and_link() -> Result<(), Box<dyn core::error::Error>> {
    let languages = heading_at("## Other languages").ok_or("no Other languages")?;
    let citations = heading_at("## Citations and licence").ok_or("no Citations")?;
    let section = README.get(languages..citations).ok_or("slice")?;
    let expected = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "excel/"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, link) in expected {
        let (_, rest) = section.split_once(&format!("\n{header}\n")).ok_or(header)?;
        let at = section.len() - rest.len();
        assert!(last < at, "{header} is out of order");
        last = at;
        let body = rest.split("\n### ").next().unwrap_or(rest);
        let status_ok = body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status_ok, "{header}: no status");
        assert!(body.contains(&format!("]({link})")) || body.contains(&format!("]: {link}")));
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(link);
        assert!(path.exists(), "{header}: {link} does not exist");
    }
    Ok(())
}

#[test]
fn readme_example_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
    // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
    let series = coeffs.get(..len).ok_or("length")?;
    let y = eval_series_on(iv, series, 1.5)?; // 2.25
    let area = definite_integral(iv, series)?; // 8/3
    assert!((y - 2.25).abs() < 1e-12);
    assert!((area - 8.0 / 3.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn readme_blocks_match_test_bodies() -> Result<(), Box<dyn core::error::Error>> {
    let blocks = README.split("```rust\n").skip(1).collect::<Vec<_>>();
    assert_eq!(
        blocks.len(),
        1,
        "each README Rust block needs a runnable copy here"
    );
    let block = blocks
        .first()
        .ok_or("Rust block missing")?
        .split_once("\n```")
        .ok_or("Rust block end missing")?
        .0;
    let (_, function) = include_str!("readme_for_users.rs")
        .split_once("fn readme_example_block_1()")
        .ok_or("test function missing")?;
    let (_, body) = function.split_once("{\n").ok_or("test body missing")?;
    let (body, _) = body.split_once("\n    Ok(())").ok_or("test end missing")?;
    let expected = body
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(block, expected);
    Ok(())
}
