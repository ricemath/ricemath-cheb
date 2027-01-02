//! Deferred batch calls must not hide missing COBOL functions.

use core::fmt::Write;
use std::{fs, path::Path, process::Command};

#[test]
fn cobol_batch_gaps_need_page_entries_and_preserve_unknown_checks() {
    // Given the two batch gaps, when coverage runs, then their page entries are required.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("cobol/tools/check_coverage.py");
    if !script.is_file() {
        eprintln!("COBOL coverage needs the repository language folder; skipped");
        return;
    }
    let work = root
        .join("target")
        .join(format!("cobol-batch-{}", std::process::id()));
    for folder in ["capi/include", "cobol/test", "cobol/example"] {
        fs::create_dir_all(work.join(folder)).unwrap();
    }
    let mut header = String::new();
    let mut source = String::new();
    for i in 0..41 {
        writeln!(header, "int32_t rm_cheb_plain_{i}(void);").unwrap();
        writeln!(source, "call \"rm_cheb_plain_{i}\"").unwrap();
    }
    for name in ["eval_series_batch", "eval_series_on_batch"] {
        writeln!(header, "int32_t rm_cheb_{name}(void);").unwrap();
    }
    fs::write(work.join("cobol/test/replay.cob"), source).unwrap();
    fs::write(work.join("cobol/test/errors.cob"), "").unwrap();
    fs::write(work.join("cobol/example/example.cob"), "").unwrap();
    let page = "`eval_series_batch`, `eval_series_on_batch`: the other languages get the batch calls with a later task\n";
    for (label, docs, extra, expected) in [
        ("documented gaps", page, "", true),
        ("missing entries", "", "", false),
        ("one missing entry", "`eval_series_batch`", "", false),
        (
            "unknown function",
            page,
            "int32_t rm_cheb_unknown_batch(void);\n",
            false,
        ),
    ] {
        fs::write(
            work.join("capi/include/ricemath_cheb.h"),
            format!("{header}{extra}"),
        )
        .unwrap();
        fs::write(work.join("cobol/README.md"), docs).unwrap();
        let output = Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg(&work)
            .output()
            .unwrap();
        assert_eq!(
            output.status.success(),
            expected,
            "{label}: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    fs::remove_dir_all(work).unwrap();
}
