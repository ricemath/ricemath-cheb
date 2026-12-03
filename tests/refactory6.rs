//! Regression checks for the Python gate checks. These need only the standard library.
use std::process::Command;

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("python3 is required by the project gate");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn fixture_checks_report_digest_header_and_rows() {
    // Given an invalid fixture, when it is checked, then all three faults keep their order.
    python(
        r#"
import hashlib, runpy, tempfile
from pathlib import Path
checker = runpy.run_path('tools/check_fixtures.py')
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    checker['check_file'].__globals__['FIX'] = root
    path = root / 'probe.tsv'
    path.write_text('bad header\ncolumns\nrow\n', encoding='utf-8')
    errors = []
    checker['check_file'](path, 'probe.tsv', 'wrong', '0', errors)
    assert errors == [
        'probe.tsv: sha256 differs from MANIFEST (hand edit, or generator not run)',
        'probe.tsv: first line is not the generator header',
        'probe.tsv: 2 data rows, MANIFEST says 0',
    ], errors
    path.write_text(checker['HEADER'] + 'test\ncolumns\nrow\n', encoding='utf-8')
    errors = []
    checker['check_file'](path, 'probe.tsv', hashlib.sha256(path.read_bytes()).hexdigest(),
                          '1', errors)
    assert errors == [], errors
"#,
    );
}

#[test]
fn spec_checks_report_missing_keys_and_bad_routes() {
    // Given invalid specs, when checked, then missing keys and invalid routes are reported.
    python(
        r#"
import runpy, tempfile
from pathlib import Path
checker = runpy.run_path('tools/check_specs.py')
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    checker['check_spec'].__globals__['ROOT'] = root
    path = root / 'probe.yaml'
    path.write_text('name: probe\n', encoding='utf-8')
    errors = []
    checker['check_spec'](path, {}, {}, errors)
    missing = [key for key in checker['KEYS'] if key != 'name']
    assert errors == [f'probe.yaml: missing keys {missing}'], errors
errors = []
tests = checker['check_validation']('  read: via\n  - route: O\n  test: tests/a.rs\n',
                                    Path('probe.yaml'), errors)
assert tests == ['tests/a.rs'], tests
assert errors == [
    'probe.yaml: each citation with read: via needs a via: line',
    'probe.yaml: needs the routes O, X and P, each with a test',
], errors
"#,
    );
}
