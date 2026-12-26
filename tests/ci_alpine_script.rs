//! The Alpine job runs its script with `sh`, so the script must not use bash arrays.
#![cfg(test)]
#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Stdio};

/// The workflow lives outside the crate, so the crates.io package does not contain it.
/// Returns None there; the tests then have nothing to check and return early.
fn workflow() -> Option<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/release-ci.yml"
    );
    std::fs::read_to_string(path).ok()
}

/// Returns the text of the `sh -eu -c '...'` script of the "Test in Alpine" step.
fn alpine_script(workflow: &str) -> &str {
    let job = workflow
        .split("Test in Alpine")
        .nth(1)
        .expect("Alpine step present");
    let start = job.find("sh -eu -c '").expect("sh -eu -c script present") + "sh -eu -c '".len();
    let rest = &job[start..];
    let end = rest.find("\n            '").expect("closing quote present");
    &rest[..end]
}

#[test]
fn alpine_script_has_no_bash_array() {
    let Some(wf) = workflow() else { return };
    let script = alpine_script(&wf);
    assert!(!script.contains("=("), "bash array found in Alpine script");
    assert!(script.contains("set -- "), "positional parameters expected");
}

#[test]
fn alpine_script_parses_under_sh() {
    let Some(wf) = workflow() else { return };
    let script = alpine_script(&wf);
    let mut child = Command::new("sh")
        .arg("-n")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh available");
    child
        .stdin
        .take()
        .expect("stdin piped")
        .write_all(script.as_bytes())
        .expect("write script");
    let out = child.wait_with_output().expect("sh finished");
    assert!(
        out.status.success(),
        "sh -n failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
