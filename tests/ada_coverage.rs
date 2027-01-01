//! Coverage of the Ada folder against the C header.
//!
//! Every function that `capi/include/ricemath_cheb.h` declares must have an Ada
//! subprogram of the same name (Ada names are case-insensitive, `_` kept).
//! A missing name must be in the tracked language gap list or it fails the test.
//! The `_f32` forms are not listed: the Ada packages are generic over `Real`,
//! so one Ada subprogram serves both precisions.

use std::fs;
use std::path::{Path, PathBuf};

/// C names that Ada offers under another name, each with the place that says so.
const ALIASES: &[(&str, &str)] = &[
    // docs/ada.md: "The C name fast_work_len is Work_Length."
    ("fast_work_len", "work_length"),
    // docs/ada.md: the C names error_kind, error_kind_name and status_name
    // are the field Kind of the Error record and its literals.
    ("error_kind", "kind"),
    ("error_kind_name", "kind"),
    ("status_name", "kind"),
    // docs/ada.md: the C name version is the constant Version.
    ("version", "version"),
];

/// Names of C functions that Ada does not offer, each with its reason.
/// Only a real reason is accepted here. "Not written yet" is not a reason.
const EXCEPTIONS: &[(&str, &str)] = &[];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Returns the C names (without the `rm_cheb_` prefix and without `_f32`).
fn c_names(header: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in header.lines() {
        let line = line.trim();
        if !line.ends_with(");") {
            continue;
        }
        let Some(start) = line.find("rm_cheb_") else {
            continue;
        };
        let rest = &line[start + "rm_cheb_".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        let Some(after) = rest.get(name.len()..) else {
            continue;
        };
        if !after.trim_start().starts_with('(') {
            continue;
        }
        if ["_ratio", "_i64"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
            && header.contains(&format!("rm_cheb_{}(", name.rsplit_once('_').unwrap().0))
        {
            continue;
        }
        let base = name.strip_suffix("_f32").unwrap_or(&name).to_string();
        if !names.contains(&base) {
            names.push(base);
        }
    }
    names
}

/// Returns the lower-cased names of all Ada functions and procedures in `ada/src`.
fn ada_names(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let entries = fs::read_dir(dir).expect("read ada/src");
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("ads") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read Ada spec");
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            for pair in words.windows(2) {
                if pair[0].eq_ignore_ascii_case("function")
                    || pair[0].eq_ignore_ascii_case("procedure")
                {
                    let word: String = pair[1]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    names.push(word.to_ascii_lowercase());
                }
            }
        }
    }
    names
}

/// Returns every identifier (lower-cased) in the Ada specs, for aliases that
/// name a constant or a record field.
fn ada_words(dir: &Path) -> Vec<String> {
    let mut words = Vec::new();
    for entry in fs::read_dir(dir).expect("read ada/src") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("ads") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read Ada spec");
        for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if !word.is_empty() {
                words.push(word.to_ascii_lowercase());
            }
        }
    }
    words
}

#[test]
fn ada_folder_has_every_c_function_or_a_reason() {
    let root = repo_root();
    if !root.join("ada/src").is_dir() || !root.join("capi/include/ricemath_cheb.h").is_file() {
        eprintln!("Ada coverage needs the repository language folders; skipped");
        return;
    }
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_cheb.h")).expect("read C header");
    let ada = ada_names(&root.join("ada/src"));
    let words = ada_words(&root.join("ada/src"));
    let gaps = fs::read_to_string(root.join("tools/language_gaps/ada.txt")).unwrap_or_default();
    let gaps: Vec<&str> = gaps
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.ends_with("_f32"))
        .collect();
    let names = c_names(&header);
    for gap in &gaps {
        assert!(
            names.iter().any(|name| name == gap),
            "unknown Ada gap: {gap}"
        );
        assert!(
            !ada.iter().any(|name| name == gap),
            "finished Ada gap: {gap}"
        );
    }
    let missing = missing_names(&names, &ada, &words, &gaps);
    assert!(
        missing.is_empty(),
        "C functions missing from ada/src (write them or track them in tools/language_gaps/ada.txt): {missing:?}"
    );
}

fn missing_names<'a>(
    names: &'a [String],
    ada: &[String],
    words: &[String],
    gaps: &[&str],
) -> Vec<&'a String> {
    let mut missing = Vec::new();
    for name in names {
        if gaps.contains(&name.as_str()) {
            continue;
        }
        if EXCEPTIONS
            .iter()
            .any(|(n, reason)| *n == name && !reason.is_empty())
        {
            continue;
        }
        let alias = ALIASES.iter().find(|(n, _)| *n == name).map(|(_, a)| *a);
        let found = match alias {
            Some(a) => words.iter().any(|x| x == a),
            None => ada.contains(name),
        };
        if !found {
            missing.push(name);
        }
    }
    missing
}

#[test]
fn ada_coverage_detects_a_missing_function() {
    // A copy of the header with an extra function must name the new function.
    let extra = "int32_t rm_cheb_no_such_function(rm_cheb_slice values, double *out);";
    let names = c_names(extra);
    assert_eq!(names, vec!["no_such_function".to_string()]);
    let ada = ["barycentric_eval".to_string()];
    let gaps = ["eval_series_batch", "eval_series_on_batch"];
    let missing = missing_names(&names, &ada, &[], &gaps);
    assert_eq!(missing, vec![&"no_such_function".to_string()]);
    let batch_names = c_names("int32_t rm_cheb_eval_series_batch(void);");
    assert_eq!(
        missing_names(&batch_names, &ada, &[], &gaps),
        Vec::<&String>::new()
    );
    assert_eq!(
        missing_names(&batch_names, &ada, &[], &[]),
        vec![&batch_names[0]]
    );
}
