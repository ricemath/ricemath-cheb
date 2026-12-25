//! Given public function docs, when the lint runs, then it checks each required section.

use std::process::Command;

mod tool_present;

#[test]
fn public_function_docs_reject_missing_sections() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(result) => result,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn public_function_docs_pass_on_crate() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = match Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
    {
        Ok(result) => result,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(status.success());
}
