//! Deferred C number forms must not hide missing Fortran functions.
use core::fmt::Write;
use std::{fs, path::Path, process::Command};

fn plain_functions() -> (String, String) {
    let mut header = String::new();
    let mut module = String::new();
    for n in 0..41 {
        writeln!(header, "int32_t rm_cheb_plain_{n}(void);").unwrap();
        writeln!(module, "public :: plain_{n}").unwrap();
    }
    (header, module)
}

#[test]
fn fortran_coverage_checks_documented_forms_and_plain_functions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("fortran/tools/check_coverage.py");
    if !script.is_file() {
        return;
    }
    let work = root
        .join("target")
        .join(format!("fortran-coverage-{}", std::process::id()));
    fs::create_dir_all(work.join("capi/include")).unwrap();
    fs::create_dir_all(work.join("fortran/src")).unwrap();
    let (header, module) = plain_functions();
    let forms = "int32_t rm_cheb_plain_0_ratio(void);\nint32_t rm_cheb_plain_0_i64(void);\n";
    let page = ["ratio", "i64"]
        .map(|suffix| {
            format!(
                "| `rm_cheb_plain_0_{suffix}` | the forms of this language come with its own task |\n"
            )
        })
        .concat();
    let batch =
        "int32_t rm_cheb_eval_series_batch(void);\nint32_t rm_cheb_eval_series_on_batch(void);\n";
    let batch_page = ["eval_series_batch", "eval_series_on_batch"]
        .map(|name| {
            format!(
                "| `rm_cheb_{name}` | the other languages get the batch calls with a later task |\n"
            )
        })
        .concat();
    for (label, extra, source, docs, expected) in [
        ("documented batch calls", batch, module.clone(), batch_page.clone(), true),
        ("undocumented batch calls", batch, module.clone(), String::new(), false),
        ("batch calls without reason", batch, module.clone(), batch_page.replace("the other languages get the batch calls with a later task", ""), false),
        ("unknown batch call", "int32_t rm_cheb_unknown_batch(void);\n", module.clone(), "| `rm_cheb_unknown_batch` | the other languages get the batch calls with a later task |\n".to_owned(), false),
        (
            "documented forms",
            forms,
            module.clone(),
            page.clone(),
            true,
        ),
        (
            "no page entries",
            forms,
            module.clone(),
            String::new(),
            false,
        ),
        (
            "no reason",
            forms,
            module.clone(),
            page.replace("the forms of this language come with its own task", ""),
            false,
        ),
        (
            "missing plain function",
            forms,
            module.replace("public :: plain_0\n", ""),
            format!(
                "{page}| `rm_cheb_plain_0` | the forms of this language come with its own task |\n"
            ),
            false,
        ),
        (
            "form without plain declaration",
            "int32_t rm_cheb_orphan_ratio(void);\n",
            module.clone(),
            "| `rm_cheb_orphan_ratio` | the forms of this language come with its own task |\n"
                .to_owned(),
            false,
        ),
    ] {
        check_case(&script, &work, &header, (label, extra, source, docs, expected));
    }
    fs::remove_dir_all(work).unwrap();
}

fn check_case(
    script: &Path,
    work: &Path,
    header: &str,
    (label, extra, source, docs, expected): (&str, &str, String, String, bool),
) {
    fs::write(
        work.join("capi/include/ricemath_cheb.h"),
        format!("{header}{extra}"),
    )
    .unwrap();
    fs::write(work.join("fortran/src/ricemath_cheb.f90"), source).unwrap();
    fs::write(work.join("fortran/README.md"), docs).unwrap();
    let output = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(work)
        .output()
        .unwrap();
    assert_eq!(
        output.status.success(),
        expected,
        "{label}: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}
