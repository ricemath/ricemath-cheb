//! Checks language selection and failures with isolated command stubs.

#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn core::error::Error>>;
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repository(PathBuf);

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(root: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(root)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("start test command")
}

fn repository() -> Result<Option<Repository>, Box<dyn core::error::Error>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Use the same repository guard as tests/refactory8.rs.
    if !source.join("tools/parts.py").is_file() {
        println!("lint script: repository tools are absent from this package");
        return Ok(None);
    }
    let repo = Repository(std::env::temp_dir().join(format!(
        "cheb-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    for folder in ["tools", "wasm", "cobol", "bin", "home"] {
        std::fs::create_dir_all(repo.0.join(folder))?;
    }
    std::fs::copy(source.join("tools/lint.sh"), repo.0.join("tools/lint.sh"))?;
    std::fs::write(repo.0.join("wasm/base.js"), "// JavaScript\n")?;
    std::fs::write(
        repo.0.join("cobol/base.cob"),
        "       identification division.\n",
    )?;
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "initial",
            "--no-verify",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        assert!(run(&repo.0, "git", &args).status.success());
    }
    for tool in [
        "dirname", "mktemp", "git", "cut", "sort", "grep", "cat", "touch", "rm", "tr", "sed",
    ] {
        let found = run(&repo.0, "/bin/sh", &["-c", &format!("command -v {tool}")]);
        assert!(found.status.success());
        let target = String::from_utf8(found.stdout)?;
        std::os::unix::fs::symlink(target.trim(), repo.0.join("bin").join(tool))?;
    }
    Ok(Some(repo))
}

fn stub(repo: &Repository, status: u8) -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let node = repo.0.join("bin/node");
    std::fs::write(&node, format!("#!/bin/sh\necho stub-node\nexit {status}\n"))?;
    std::fs::set_permissions(node, std::fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn lint(repo: &Repository, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&repo.0)
        .env("HOME", repo.0.join("home"))
        .env("PATH", repo.0.join("bin"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run lint script")
}

#[test]
fn clean_branch_selects_no_language() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    let output = lint(&repo, &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    Ok(())
}

#[test]
fn untracked_file_selects_only_its_language() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    stub(&repo, 0)?;
    std::fs::write(repo.0.join("wasm/new.js"), "// New file\n")?;
    let output = lint(&repo, &[]);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("cobol"));
    Ok(())
}

#[test]
fn finding_exits_one_and_names_language() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    stub(&repo, 1)?;
    let output = lint(&repo, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stdout)?.contains("lint: wasm has findings"));
    Ok(())
}

#[test]
fn missing_tool_fails() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    let output = lint(&repo, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stdout)?.contains("lint: wasm has findings"));
    Ok(())
}

#[test]
fn modified_and_committed_files_select_their_language() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    stub(&repo, 0)?;
    std::fs::write(repo.0.join("wasm/base.js"), "// Changed\n")?;
    for commit in [false, true] {
        if commit {
            assert!(
                run(&repo.0, "git", &["add", "wasm/base.js"])
                    .status
                    .success()
            );
            assert!(
                run(
                    &repo.0,
                    "git",
                    &[
                        "-c",
                        "user.name=Test",
                        "-c",
                        "user.email=test@example.invalid",
                        "commit",
                        "-qm",
                        "change",
                        "--no-verify"
                    ]
                )
                .status
                .success()
            );
        }
        let output = lint(&repo, &[]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(String::from_utf8(output.stdout)?, "lint: wasm is done\n");
    }
    Ok(())
}

#[test]
fn list_requires_no_linter_and_all_reports_each_language() -> TestResult {
    let Some(repo) = repository()? else {
        return Ok(());
    };
    let listed = lint(&repo, &["--list"]);
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(String::from_utf8(listed.stdout)?, "wasm\ncobol\n");
    // The first linter fails. The second language must still run.
    stub(&repo, 17)?;
    let output = lint(&repo, &["--all"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("lint: wasm has findings"));
    assert!(text.contains("lint: cobol has findings"));
    Ok(())
}
