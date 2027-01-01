//! Check docs/c-api.md: every `c` example block compiles, runs and prints the `text` block after it,
//! and every routine of the header has its own section.
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The `c` blocks that a `text` block follows: (code, expected output).
#[cfg(all(unix, not(target_env = "musl")))]
fn examples(page: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines.get(i) == Some(&"```c") {
            let body: Vec<&str> = lines
                .iter()
                .skip(i + 1)
                .take_while(|l| **l != "```")
                .copied()
                .collect();
            let close = i + 1 + body.len();
            let mut j = close + 1;
            while lines.get(j).is_some_and(|l| l.is_empty()) {
                j += 1;
            }
            if lines.get(j) == Some(&"```text") {
                let text: Vec<&str> = lines
                    .iter()
                    .skip(j + 1)
                    .take_while(|l| **l != "```")
                    .copied()
                    .collect();
                i = j + 1 + text.len();
                out.push((body.join("\n"), text.join("\n")));
            }
        }
        i += 1;
    }
    out
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn each_example_compiles_runs_and_prints_the_text_block() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let blocks = examples(&page);
    assert!(blocks.len() >= 35, "found {} examples", blocks.len());
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let build = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-cheb-capi",
        ])
        .current_dir(&root)
        .status()
        .expect("cargo build");
    assert!(build.success());
    let lib = root.join("target/release/libricemath_cheb_capi.a");
    let dir = std::env::temp_dir().join(format!("ricemath-cheb-c-page-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("dir");
    for (k, (code, expected)) in blocks.iter().enumerate() {
        let source = if code.contains("int main") {
            code.clone()
        } else {
            format!(
                "#include \"ricemath_cheb.h\"\n#include <math.h>\n#include <stdio.h>\n\nint main(void)\n{{\n{}\n    return 0;\n}}\n",
                code.lines()
                    .map(|l| format!("    {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let src = dir.join(format!("e{k}.c"));
        let exe = dir.join(format!("e{k}"));
        fs::write(&src, source).expect("write");
        let cc = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&src)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc");
        assert!(
            cc.status.success(),
            "example {k}: {}",
            String::from_utf8_lossy(&cc.stderr)
        );
        let run = Command::new(&exe).output().expect("run");
        let got = String::from_utf8_lossy(&run.stdout);
        assert_eq!(
            got.trim_end(),
            expected,
            "example {k}: {}",
            code.lines().next().unwrap_or("")
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn each_routine_of_the_header_has_its_own_section() {
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let header = fs::read_to_string(root.join("capi/include/ricemath_cheb.h")).expect("header");
    let mut missing = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_cheb_") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        // `error_kind` decodes a code; the Errors section describes it.
        if ["_f32", "_ratio", "_i64"]
            .iter()
            .any(|ending| name.ends_with(ending))
            || name == "error_kind"
        {
            continue;
        }
        if !page.contains(&format!("### `{name}`")) {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "no section for {missing:?}");
}
