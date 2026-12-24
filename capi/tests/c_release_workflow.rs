//! Checks the C release workflow file and the C documentation. Offline.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let gate = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("no if")?;
    if !gate.contains("github.event_name == 'push'") {
        return Err("release not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")),
        Ok(())
    );
}

#[test]
fn workflow_check_fails_on_bad_input() {
    let w = read(".github/workflows/c-release.yml");
    let dispatch = w.replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
    );
    assert!(check_workflow(&dispatch).is_err());
    let unpinned = w.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&unpinned).is_err());
}

/// Split the build matrix into its entries.
fn entries(w: &str) -> Vec<String> {
    let m = w.split("        include:\n").nth(1).unwrap_or("");
    let m = m.split("    runs-on:").next().unwrap_or("");
    m.split("          - target:")
        .skip(1)
        .map(str::to_owned)
        .collect()
}

/// Given the release workflow, when the matrix is read, then it has 10 entries with the levels.
#[test]
fn matrix_has_ten_entries_with_levels() {
    let w = read(".github/workflows/c-release.yml");
    let e = entries(&w);
    assert_eq!(e.len(), 10);
    let with = |t: &str, l: &str| {
        e.iter()
            .filter(|x| x.trim_start().starts_with(t) && x.contains(&format!("level: {l}\n")))
            .count()
    };
    assert_eq!(
        e.iter().filter(|x| x.contains("level: baseline\n")).count(),
        6
    );
    assert_eq!(with("aarch64-pc-windows-msvc", "baseline"), 1);
    assert!(w.contains("os: windows-11-arm"));
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        assert_eq!(with(t, "x86-64-v3"), 1, "{t} v3");
        assert_eq!(with(t, "x86-64-v4"), 1, "{t} v4");
    }
}

/// Given the release workflow, when the flags are read, then fma is off and `native` is absent.
#[test]
fn level_builds_turn_fma_off_and_replay() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("RUSTFLAGS=-C target-cpu=${{ matrix.level }} -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("RICEMATH_CHEB_RESULTS"));
    assert!(w.contains("test_replay.py"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("tests/c-archives/cpu.rs"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
}

/// Given the docs, when the archive table is read, then the baseline archive is first.
#[test]
fn docs_have_archive_table_normal_first() {
    let d = read("docs/c-api.md");
    let base = d
        .find("| `ricemath-cheb-capi-<version>-<target>` ")
        .expect("baseline row");
    let v3 = d.find("-x86-64-v3` ").expect("v3 row");
    let v4 = d.find("-x86-64-v4` ").expect("v4 row");
    assert!(base < v3 && v3 < v4);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("aarch64-pc-windows-msvc"));
}

/// Given the CPU check program, when it is read, then it lists every feature of both levels.
#[test]
fn cpu_program_names_all_features() {
    let c = read("tests/c-archives/cpu.rs");
    for f in [
        "avx", "avx2", "bmi1", "bmi2", "f16c", "fma", "lzcnt", "movbe", "avx512f", "avx512bw",
        "avx512cd", "avx512dq", "avx512vl",
    ] {
        assert!(c.contains(&format!("d!(\"{f}\")")), "{f}");
    }
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-cheb/releases"));
    assert!(d.contains("ricemath-cheb-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}
