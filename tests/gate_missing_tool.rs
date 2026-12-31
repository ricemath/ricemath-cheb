//! A PATH without one tool of the list makes `require_tools` fail and name that tool.

#![cfg(unix)]

use std::path::Path;
use std::process::Command;

fn run_function(path: &str, tools: &str) -> Option<(bool, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/require_tools.sh").is_file() {
        println!("gate tools: repository tools are absent from this package");
        return None;
    }
    let script = format!(". tools/require_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(root)
        .env("PATH", path)
        .output()
        .expect("start bash");
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn missing_tool_fails_and_is_named() {
    let Some((ok, err)) = run_function("/usr/bin:/bin", "sh no-such-tool-a no-such-tool-b") else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("MISSING TOOL: no-such-tool-a"), "{err}");
    assert!(err.contains("MISSING TOOL: no-such-tool-b"), "{err}");
    assert!(!err.contains("MISSING TOOL: sh"), "{err}");
}

#[test]
fn present_tools_pass() {
    let Some((ok, err)) = run_function("/usr/bin:/bin", "sh ls") else {
        return;
    };
    assert!(ok, "{err}");
}
