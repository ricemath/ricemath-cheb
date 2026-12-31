//! Tests for `tools/python/build_sdist.sh` and for the workflow files that build the source package.
//! The script runs in a copy of the tree with a fake maturin, so no network and no real build is needed.
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(unix)]
fn write_exec(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

// A tree with the real script, the root licence files, and python/ holding copies of them.
#[cfg(unix)]
fn make_tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("tools/python")).unwrap();
    fs::create_dir_all(base.join("python")).unwrap();
    fs::copy(
        repo_root().join("tools/python/build_sdist.sh"),
        base.join("tools/python/build_sdist.sh"),
    )
    .unwrap();
    for f in LICENCES {
        fs::write(base.join(f), format!("root text of {f}\n")).unwrap();
        fs::write(base.join("python").join(f), format!("root text of {f}\n")).unwrap();
    }
    base
}

// A fake maturin: refuses to run while python/ holds a licence copy (as the real one does),
// then writes a source archive that takes the licence files from the root.
// Exit code 7 is used by the failure test.
#[cfg(unix)]
fn fake_maturin(base: &Path, fail: bool) -> PathBuf {
    let path = base.join("fake-maturin");
    let body = if fail {
        "#!/usr/bin/env bash\nexit 7\n".to_string()
    } else {
        "#!/usr/bin/env bash\n\
set -eu\n\
[ \"$1\" = sdist ] && [ \"$2\" = --out ] || exit 4\n\
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do\n\
  if [ -e \"$f\" ]; then echo \"File $f was already added\" >&2; exit 3; fi\n\
done\n\
work=$(mktemp -d)\n\
mkdir \"$work/pkg-1.0\"\n\
cp ../LICENSE-MIT ../LICENSE-APACHE ../NOTICE \"$work/pkg-1.0/\"\n\
tar -czf \"$3/pkg-1.0.tar.gz\" -C \"$work\" pkg-1.0\n"
            .to_string()
    };
    write_exec(&path, &body);
    path
}

#[cfg(unix)]
fn run_script(base: &Path, maturin: &Path, out: &str) -> std::process::Output {
    Command::new("bash")
        .arg(base.join("tools/python/build_sdist.sh"))
        .arg(out)
        .env("MATURIN", maturin)
        .current_dir(base)
        .output()
        .unwrap()
}

#[cfg(unix)]
fn archive_names(path: &Path) -> Vec<String> {
    let out = Command::new("tar").arg("-tzf").arg(path).output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

#[cfg(unix)]
fn assert_copies_back(base: &Path) {
    for f in LICENCES {
        let text = fs::read_to_string(base.join("python").join(f))
            .unwrap_or_else(|_| panic!("python/{f} not back after the script"));
        assert_eq!(text, format!("root text of {f}\n"));
    }
}

#[test]
#[cfg(unix)]
fn script_builds_with_copies_present_and_restores_them() {
    // Cargo also runs this test from the unpacked crate. The repository helper is not part of
    // that crate, so only run this repository integration check when the helper is present.
    if !repo_root().join("tools/python/build_sdist.sh").is_file() {
        return;
    }
    let base = make_tree("sdist_script_copies_present");
    let maturin = fake_maturin(&base, false);
    let out = run_script(&base, &maturin, "sdist-out");
    assert!(
        out.status.success(),
        "script failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let names = archive_names(&base.join("sdist-out/pkg-1.0.tar.gz"));
    for f in LICENCES {
        let want = format!("pkg-1.0/{f}");
        let count = names.iter().filter(|n| **n == want).count();
        assert_eq!(
            count, 1,
            "{want} must appear once, found {count}: {names:?}"
        );
    }
    assert_copies_back(&base);
}

#[test]
#[cfg(unix)]
fn script_restores_copies_after_a_failed_build() {
    if !repo_root().join("tools/python/build_sdist.sh").is_file() {
        return;
    }
    let base = make_tree("sdist_script_failure");
    let maturin = fake_maturin(&base, true);
    let out = run_script(&base, &maturin, "sdist-out");
    assert!(
        !out.status.success(),
        "a failed maturin must fail the script"
    );
    assert_copies_back(&base);
}

#[test]
fn workflows_do_not_run_maturin_sdist_directly() {
    let dir = repo_root().join(".github/workflows");
    if !dir.is_dir() {
        return;
    }
    let mut checked = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).unwrap();
        for (no, line) in text.lines().enumerate() {
            assert!(
                !line.contains("maturin sdist"),
                "{}:{} runs maturin sdist directly",
                path.display(),
                no + 1
            );
        }
    }
    assert!(checked > 0, "no workflow files found");
    let wheels = fs::read_to_string(dir.join("wheels.yml")).unwrap();
    assert!(wheels.contains("bash tools/python/build_sdist.sh sdist-out"));
    assert!(!wheels.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}
