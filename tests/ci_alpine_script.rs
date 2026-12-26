//! The Alpine job runs its script with `sh`, so the script must not use bash arrays.
#![cfg(test)]
#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Stdio};

const WORKFLOW: &str = include_str!("../.github/workflows/release-ci.yml");

/// Returns the text of the `sh -eu -c '...'` script of the "Test in Alpine" step.
fn alpine_script() -> &'static str {
    let job = WORKFLOW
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
    let script = alpine_script();
    assert!(!script.contains("=("), "bash array found in Alpine script");
    assert!(script.contains("set -- "), "positional parameters expected");
}

#[test]
fn alpine_script_parses_under_sh() {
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
        .write_all(alpine_script().as_bytes())
        .expect("write script");
    let out = child.wait_with_output().expect("sh finished");
    assert!(
        out.status.success(),
        "sh -n failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
