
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
        let Some((_, rest)) = statement.split_once("pub use ").and_then(|(_, s)| s.split_once("::")) else {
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
    let deeper = if heading.starts_with("###") { rest.find("\n### ") } else { None };
    let end = deeper.into_iter().chain(rest.find("\n## ")).min().unwrap_or(rest.len());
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

/// Returns each Rust block of the README, with the text block that follows it. The blocks in a
/// function section have an indent of two spaces. This function removes it.
fn blocks() -> Result<Vec<(String, String)>, Box<dyn core::error::Error>> {
    let mut found = Vec::new();
    let mut lines = README.lines();
    while let Some(line) = lines.next() {
        if line.trim_start() != "```rust" {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let mut take = |lines: &mut core::str::Lines<'static>| -> Result<String, Box<dyn core::error::Error>> {
            let mut text = Vec::new();
            for next in lines.by_ref() {
                if next.trim_start() == "```" {
                    return Ok(text.join("\n"));
                }
                text.push(next.get(indent..).unwrap_or(""));
            }
            Err("block end missing".into())
        };
        let code = take(&mut lines)?;
        for want in ["", "Printed result:", "", "```text"] {
            let got = lines.next().ok_or("no printed result")?;
            assert_eq!(got.trim(), want, "the printed result must follow the Rust block");
        }
        found.push((code, take(&mut lines)?));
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
        assert!(code == body || code == program,"{name}: the README block differs from its copy");
        OUT.with(|out| out.borrow_mut().clear());
        run()?;
        let got = OUT.with(|out| out.borrow().clone());
        assert_eq!(got.trim_end(), printed, "{name}: the printed result differs\nEXAMPLE {name}\n{got}END");
    }
    Ok(())
}
