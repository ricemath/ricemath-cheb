//! Gap lists stay separate, shrink, and reject invalid paths.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Option<Self> {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tool = repo.join("tools/check_language_functions.py");
        assert!(tool.is_file() || !repo.join(".git").exists());
        if !tool.is_file() || Command::new("python3").arg("--version").output().is_err() {
            return None;
        }
        let tree = Self(
            std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id())),
        );
        fs::create_dir_all(tree.0.join("tools")).unwrap();
        fs::copy(tool, tree.0.join("tools/check_language_functions.py")).unwrap();
        tree.put(
            "capi/include/ricemath_cheb.h",
            "void rm_cheb_alpha(void);\nvoid rm_cheb_beta(void);\n",
        );
        tree.put("go/library.go", "package cheb\n");
        tree.put("java/Library.java", "class Library {}\n");
        Some(tree)
    }

    fn put(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.0.join(name)).unwrap()
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
        )
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .arg("-c")
            .arg("user.name=Gap test")
            .arg("-c")
            .arg("user.email=gap@example.invalid")
            .arg("-c")
            .arg("commit.gpgsign=false")
            .arg("-c")
            .arg("core.hooksPath=/dev/null")
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn creates_one_sorted_file_for_each_language() {
    // Given two languages lack the same functions, when written, then each has its own sorted list.
    let Some(tree) = Tree::new("create") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    for language in ["go", "java"] {
        assert_eq!(
            tree.read(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}alpha\nbeta\n").as_bytes()
        );
    }
    assert!(tree.run(&[]).0);
    assert!(!tree.0.join("tools/language_gaps.txt").exists());
}

#[test]
fn reports_finished_functions_and_changes_only_their_language() {
    // Given one function is now present, when written, then the other language keeps its bytes and time.
    let Some(tree) = Tree::new("shrink") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    tree.put(
        "tools/language_gaps/java.txt",
        &format!("{HEAD}# Keep these bytes.\nalpha\nbeta\n"),
    );
    let other = tree.read("tools/language_gaps/java.txt");
    let modified = fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
        .unwrap()
        .modified()
        .unwrap();
    tree.put("go/library.go", "package cheb\nfunc Alpha() {}\n");
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("go: alpha is there: run --write"),
        "{text}"
    );
    assert!(tree.run(&["--write"]).0);
    assert_eq!(
        tree.read("tools/language_gaps/go.txt"),
        format!("{HEAD}beta\n").as_bytes()
    );
    assert_eq!(tree.read("tools/language_gaps/java.txt"), other);
    assert_eq!(
        fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
            .unwrap()
            .modified()
            .unwrap(),
        modified
    );
}

#[test]
fn never_adds_a_gap_even_when_a_language_file_is_absent() {
    // Given an existing folder, when another function is absent, then write reports it and adds no line.
    let Some(tree) = Tree::new("no_add") else {
        return;
    };
    tree.put("tools/language_gaps/go.txt", &format!("{HEAD}alpha\n"));
    let (ok, text) = tree.run(&["--write"]);
    assert!(
        !ok && text.contains("go: beta is absent") && text.contains("java: alpha is absent"),
        "{text}"
    );
    assert_eq!(
        tree.read("tools/language_gaps/go.txt"),
        format!("{HEAD}alpha\n").as_bytes()
    );
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
}

#[test]
fn removes_empty_lists_without_recreating_them() {
    // Given all functions become present, when written twice, then no language file remains.
    let Some(tree) = Tree::new("empty") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    assert!(tree.0.join("tools/language_gaps/go.txt").is_file());
    tree.put(
        "go/library.go",
        "package cheb\nfunc Alpha() {}\nfunc Beta() {}\n",
    );
    assert!(tree.run(&["--write"]).0);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert!(tree.run(&["--write"]).0);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
}

#[test]
fn rejects_wrong_file_names_and_old_gap_file() {
    // Given an invalid file name or the old list, when checked or written, then fail with repair commands.
    for bad in [
        "tools/language_gaps/unknown.txt",
        "tools/language_gaps/go.md",
        "tools/language_gaps.txt",
    ] {
        let Some(tree) = Tree::new(&bad.replace('/', "_").replace('.', "_")) else {
            return;
        };
        tree.put(bad, "alpha\n");
        for mode in [vec![], vec!["--write"]] {
            let (ok, text) = tree.run(&mode);
            assert!(!ok && text.contains(bad), "{text}");
            if bad == "tools/language_gaps.txt" {
                assert!(text.contains("git rm tools/language_gaps.txt"), "{text}");
                assert!(
                    text.contains("python3 -I tools/check_language_functions.py --write"),
                    "{text}"
                );
            }
        }
    }
}

#[test]
fn rejects_malformed_function_lines() {
    // Given a damaged list, when checked, then fail rather than ignore its contents.
    let Some(tree) = Tree::new("malformed") else {
        return;
    };
    for line in ["alpha: go", "<<<<<<<", "alpha beta"] {
        tree.put("tools/language_gaps/go.txt", &format!("{HEAD}{line}\n"));
        let (ok, text) = tree.run(&[]);
        assert!(!ok && text.contains("invalid function name"), "{text}");
    }
}

#[test]
fn different_languages_finish_the_same_function_without_a_merge_conflict() {
    // Given separate language edits, when Git merges them, then both shorter lists remain.
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(tree) = Tree::new("merge") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    tree.git(&["init", "--quiet"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "--quiet", "-m", "Initial lists"]);
    tree.git(&["checkout", "--quiet", "-b", "first"]);
    tree.put("go/library.go", "package cheb\nfunc Alpha() {}\n");
    assert!(tree.run(&["--write"]).0);
    tree.git(&["add", "."]);
    tree.git(&["commit", "--quiet", "-m", "Finish one language"]);
    tree.git(&["checkout", "--quiet", "-b", "second", "HEAD~1"]);
    tree.put("java/Library.java", "class Library { void alpha() {} }\n");
    assert!(tree.run(&["--write"]).0);
    tree.git(&["add", "."]);
    tree.git(&["commit", "--quiet", "-m", "Finish another language"]);
    tree.git(&["merge", "--quiet", "--no-edit", "first"]);
    for language in ["go", "java"] {
        assert_eq!(
            tree.read(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}beta\n").as_bytes()
        );
    }
    assert!(tree.run(&[]).0);
}

#[test]
fn documents_the_base_version_and_repair_command() {
    // Given a list conflict, when the writer reads the rules, then the base and repair command are named.
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in ["AGENTS.md", "docs/language-coverage.md"] {
        let path = repo.join(file);
        if !path.is_file() && !repo.join(".git").exists() {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        for rule in [
            "tools/language_gaps/LANGUAGE.txt",
            "change only the file of your language",
            "take the version of the base",
            "`git rm`",
            "python3 -I tools/check_language_functions.py --write",
            "Never join both sides",
        ] {
            assert!(text.contains(rule), "{file}: {rule}");
        }
    }
}

#[test]
fn keeps_exception_checks_strict() {
    // Given an invalid reason or unused exception, when checked, then the original error remains.
    let Some(tree) = Tree::new("exceptions") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    tree.put("docs/language-coverage.md", "| go | alpha | later |\n");
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("go: alpha: this is no reason: later"),
        "{text}"
    );
    tree.put(
        "docs/language-coverage.md",
        "| go | unknown | No C equivalent. |\n",
    );
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("go: unknown: the exception is not necessary"),
        "{text}"
    );
    tree.put(
        "docs/language-coverage.md",
        "| go | alpha | No C equivalent. |\n",
    );
    assert!(tree.run(&["--write"]).0);
    assert_eq!(
        tree.read("tools/language_gaps/go.txt"),
        format!("{HEAD}beta\n").as_bytes()
    );
}
