//! Checks that the Linux shared library has a SONAME and that a program linked with its full path
//! records only the short name. Linux only; uses `readelf` and the C compiler.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_cheb_capi.so";

/// The target folder: `CARGO_TARGET_DIR`, or the target/ folder of the workspace.
fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    )
}

/// The library in the first folder that holds it. Order: debug, then release; in each, the folder
/// of the target triple (when `CARGO_BUILD_TARGET` is set), then the plain folder.
fn find_shared_library(target: &Path) -> Option<PathBuf> {
    let triple = std::env::var("CARGO_BUILD_TARGET").ok();
    for profile in ["debug", "release"] {
        let plain = target.join(profile);
        let with_triple = triple.as_ref().map(|t| target.join(t).join(profile));
        for dir in with_triple.into_iter().chain(core::iter::once(plain)) {
            let path = dir.join(SHORT);
            if path.exists() {
                return Some(path);
            }
        }
    }
    None
}

/// True for a musl build, or for a run on a target other than the build machine (an emulated or
/// cross job sets `CARGO_BUILD_TARGET`). On these, no shared library is an accepted outcome.
fn musl_or_other_system() -> bool {
    cfg!(target_env = "musl") || std::env::var_os("CARGO_BUILD_TARGET").is_some()
}

/// Build the cdylib (cargo does not build it for integration tests) and return its path.
/// Returns `None` on musl or on another system when no shared library exists there.
fn shared_library() -> Result<Option<PathBuf>, String> {
    let target = target_dir();
    if let Some(path) = find_shared_library(&target) {
        return Ok(Some(path));
    }
    if musl_or_other_system() {
        let line =
            "soname: no shared library for this target (musl or other system); test skipped\n";
        let _ = std::io::Write::write_all(&mut std::io::stdout(), line.as_bytes());
        return Ok(None);
    }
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
        .map_err(|e| format!("run cargo build: {e}"))?;
    assert!(status.success(), "cargo build of the cdylib failed");
    let path = find_shared_library(&target)
        .ok_or_else(|| format!("missing {SHORT} in {}", target.display()))?;
    Ok(Some(path))
}

/// The `[name]` values of the `tag` lines of `readelf -d`, such as NEEDED or SONAME.
fn dynamic_names(path: &Path, tag: &str) -> Result<Vec<String>, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("run readelf: {e}"))?;
    assert!(out.status.success(), "readelf failed on {}", path.display());
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains(tag))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_owned())
        })
        .collect())
}

/// Given a Linux build, when the library is read, then its SONAME is the short name lib<name>.so.
#[test]
fn shared_library_has_short_soname() -> Result<(), String> {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    assert_eq!(dynamic_names(&lib, "(SONAME)")?, vec![SHORT.to_owned()]);
    Ok(())
}

/// Given the library and a program linked with its full path, when the NEEDED list is read,
/// then it holds only the short name and no folder.
#[test]
fn program_linked_by_full_path_needs_short_name() -> Result<(), String> {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let dir = std::env::temp_dir().join(format!("cheb-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("temp folder: {e}"))?;
    let src = dir.join("main.c");
    let prog = dir.join("prog");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;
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
        .map_err(|e| format!("run cc: {e}"))?;
    assert!(status.success(), "link failed");
    let needed = dynamic_names(&prog, "(NEEDED)");
    let _ = std::fs::remove_dir_all(&dir);
    let needed = needed?;
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED: {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a folder: {needed:?}"
    );
    Ok(())
}
