//! Reads the release workflows and checks that each program they call is installed, each `$LIB_`
//! name is defined, and each Java job has the setup-java step.
use std::fs;
use std::path::Path;

/// Split a workflow into jobs: (job name, text). Jobs start at a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn calls(job: &str, prog: &str) -> Option<usize> {
    job.lines().position(|l| {
        let t = l.trim_start().trim_start_matches("run:").trim_start();
        t.starts_with(&format!("{prog} "))
            || t.contains(&format!(" {prog} ")) && !t.starts_with('#')
            || t.contains(&format!("&& {prog} "))
    })
}

fn lib_names(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        v.push(text[s..e].to_string());
        i = e;
    }
    v
}

fn defined(text: &str, name: &str) -> bool {
    text.lines()
        .any(|l| l.trim_start().starts_with(&format!("{name}:")))
}

/// Returns the list of faults of one workflow text.
fn faults(file: &str, text: &str) -> Vec<String> {
    let mut f = Vec::new();
    for n in lib_names(text) {
        if !defined(text, &n) {
            f.push(format!("{file}: {n} is used and not defined"));
        }
    }
    for (job, body) in jobs(text) {
        for prog in ["cpanm", "pytest"] {
            if let Some(at) = calls(&body, prog) {
                let before: String = body.lines().take(at).collect::<Vec<_>>().join("\n");
                let install_ok = match prog {
                    "cpanm" => {
                        before.contains("install -y cpanminus")
                            && before
                                .contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"")
                    }
                    _ => before.contains("pip install") && before.contains("pytest"),
                };
                if !install_ok {
                    f.push(format!(
                        "{file}: job {job} calls {prog} with no earlier install"
                    ));
                }
            }
        }
        let java = ["javac", "java", "mvn"]
            .iter()
            .any(|p| calls(&body, p).is_some());
        if java && !body.contains("actions/setup-java@") {
            f.push(format!(
                "{file}: job {job} uses Java with no setup-java step"
            ));
        }
        if java && (body.contains("JAVA_HOME_") || body.contains("${!var")) {
            f.push(format!(
                "{file}: job {job} searches for a Java on the machine"
            ));
        }
    }
    f
}

#[test]
fn workflows_have_no_missing_programs_or_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("skipped: .github/workflows is not in this package");
        return;
    }
    let mut all = Vec::new();
    for name in [
        "cpan.yml",
        "maven.yml",
        "release.yml",
        "npm.yml",
        "wheels.yml",
        "nuget.yml",
        "release-ci.yml",
    ] {
        let text = fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        all.extend(faults(name, &text));
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let bad = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_B\"\n";
    let f = faults("t.yml", bad);
    assert_eq!(f, vec!["t.yml: LIB_B is used and not defined".to_string()]);
}

#[test]
fn cpanm_without_install_and_java_without_setup_fail() {
    let bad =
        "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n      - run: mvn -B package\n";
    let f = faults("t.yml", bad);
    assert_eq!(f.len(), 2, "{f:?}");
}
