//! Given public function docs, when the lint runs, then it checks each required section.

use std::process::Command;

#[test]
fn public_function_docs_reject_missing_sections() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the standard library documentation lint tests");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn public_function_docs_pass_on_crate() {
    let status = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("run the crate documentation lint");
    assert!(status.success());
}
