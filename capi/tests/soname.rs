//! Checks that the Linux shared library has a SONAME and that a program linked with its full path
//! records only the short name. Linux only; uses `readelf` and the C compiler.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_cheb_capi.so";

/// Build the cdylib (cargo does not build it for integration tests) and return its path.
fn shared_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let status = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "-p",
            "ricemath-cheb-capi",
            "--lib",
        ])
        .status()
        .expect("run cargo build");
    assert!(status.success(), "cargo build of the cdylib failed");
    let path = target.join("debug").join(SHORT);
    assert!(path.exists(), "missing {}", path.display());
    path
}

/// The `[name]` values of the `tag` lines of `readelf -d`, such as NEEDED or SONAME.
fn dynamic_names(path: &Path, tag: &str) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains(tag))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_owned())
        })
        .collect()
}

/// Given a Linux build, when the library is read, then its SONAME is the short name lib<name>.so.
#[test]
fn shared_library_has_short_soname() {
    let lib = shared_library();
    assert_eq!(dynamic_names(&lib, "(SONAME)"), vec![SHORT.to_owned()]);
}

/// Given the library and a program linked with its full path, when the NEEDED list is read,
/// then it holds only the short name and no folder.
#[test]
fn program_linked_by_full_path_needs_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("cheb-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let src = dir.join("main.c");
    let prog = dir.join("prog");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let include = format!("{}/include", env!("CARGO_MANIFEST_DIR"));
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_owned());
    let status = Command::new(cc)
        .args(["-std=c99", "-I", &include])
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&prog)
        .status()
        .expect("run cc");
    assert!(status.success(), "link failed");
    let needed = dynamic_names(&prog, "(NEEDED)");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED: {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a folder: {needed:?}"
    );
}
